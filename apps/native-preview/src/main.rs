use std::{
    borrow::Cow,
    collections::HashMap,
    env,
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
    time::Instant,
};

use bytemuck::{Pod, Zeroable};
use tiles_renderer::{
    default_preview_scene, preview_editor_overlay_batch, preview_editor_text_label_batch,
    preview_gpu_light_mask_batch, preview_lighting_overlay_batch, preview_snapshot,
    preview_sprite_batch, preview_text_atlas_pixels, preview_texture_atlases, Camera2d,
    OverlayTextLayoutContext, PreviewGpuLightMaskBatch, PreviewGpuLightMaskInstance,
    PreviewGpuLightMaskKind, PreviewGpuLightOccluderInstance, PreviewGpuLightOccluderKind,
    PreviewLightFalloff, PreviewLighting, PreviewScene, PreviewSnapshot, SpriteBatch, TextureAtlas,
    TextureFilterMode, TextureRect, PREVIEW_TEXT_ATLAS_ID,
};
use wgpu::util::DeviceExt;
use winit::{
    dpi::{LogicalSize, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};

const WINDOW_TITLE: &str = "Tiles Engine Native Preview";
const DEFAULT_WINDOW_WIDTH: f64 = 960.0;
const DEFAULT_WINDOW_HEIGHT: f64 = 640.0;
const QUAD_VERTICES: &[Vertex] = &[
    Vertex {
        position: [-0.5, -0.5],
    },
    Vertex {
        position: [0.5, -0.5],
    },
    Vertex {
        position: [0.5, 0.5],
    },
    Vertex {
        position: [-0.5, 0.5],
    },
];
const QUAD_INDICES: &[u16] = &[0, 1, 2, 0, 2, 3];
const MAX_INSTANCES: u64 = 2048;
const MAX_LIGHT_OCCLUDERS: usize = 64;
const SHADER: &str = r#"
struct VertexIn {
    @location(0) position: vec2<f32>,
    @location(1) offset: vec2<f32>,
    @location(2) scale: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) uv_origin: vec2<f32>,
    @location(5) uv_size: vec2<f32>,
    @location(6) rotation: vec2<f32>,
};

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
};

@group(0) @binding(0)
var atlas_texture: texture_2d<f32>;

@group(0) @binding(1)
var atlas_sampler: sampler;

@vertex
fn vs_main(vertex: VertexIn) -> VertexOut {
    var out: VertexOut;
    let scaled = vertex.position * vertex.scale;
    let rotated = vec2<f32>(
        scaled.x * vertex.rotation.x - scaled.y * vertex.rotation.y,
        scaled.x * vertex.rotation.y + scaled.y * vertex.rotation.x,
    );
    out.clip_position = vec4<f32>(rotated + vertex.offset, 0.0, 1.0);
    out.color = vertex.color;
    out.uv = (vertex.position + vec2<f32>(0.5, 0.5)) * vertex.uv_size + vertex.uv_origin;
    return out;
}

@fragment
fn fs_main(fragment: VertexOut) -> @location(0) vec4<f32> {
    return textureSample(atlas_texture, atlas_sampler, fragment.uv) * fragment.color;
}
"#;
const LIGHT_MASK_SHADER: &str = r#"
const MAX_LIGHT_OCCLUDERS: u32 = 64u;

struct LightOccluder {
    data0: vec4<f32>,
    data1: vec4<f32>,
};

struct LightOccluderBlock {
    count: vec4<u32>,
    occluders: array<LightOccluder, 64>,
};

@group(0) @binding(0)
var<uniform> light_occluders: LightOccluderBlock;

struct VertexIn {
    @location(0) position: vec2<f32>,
    @location(1) offset: vec2<f32>,
    @location(2) scale: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) params: vec4<f32>,
    @location(5) direction: vec2<f32>,
    @location(6) world: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) params: vec4<f32>,
    @location(3) direction: vec2<f32>,
    @location(4) world: vec4<f32>,
};

@vertex
fn vs_light_mask(vertex: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip_position = vec4<f32>(vertex.position * vertex.scale + vertex.offset, 0.0, 1.0);
    out.local = vertex.position * 2.0;
    out.color = vertex.color;
    out.params = vertex.params;
    out.direction = vertex.direction;
    out.world = vertex.world;
    return out;
}

fn falloff_strength(falloff_code: f32, normalized_distance: f32) -> f32 {
    let remaining = clamp(1.0 - normalized_distance, 0.0, 1.0);

    if falloff_code < 0.5 {
        return remaining;
    }

    if falloff_code < 1.5 {
        return remaining * remaining * (3.0 - 2.0 * remaining);
    }

    return remaining / (1.0 + normalized_distance * normalized_distance * 8.0);
}

fn point_in_rect(point: vec2<f32>, min_corner: vec2<f32>, max_corner: vec2<f32>) -> bool {
    return point.x >= min_corner.x
        && point.x <= max_corner.x
        && point.y >= min_corner.y
        && point.y <= max_corner.y;
}

fn orientation(a: vec2<f32>, b: vec2<f32>, c: vec2<f32>) -> f32 {
    return (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
}

fn point_on_segment(point: vec2<f32>, start: vec2<f32>, end: vec2<f32>) -> bool {
    return point.x >= min(start.x, end.x)
        && point.x <= max(start.x, end.x)
        && point.y >= min(start.y, end.y)
        && point.y <= max(start.y, end.y);
}

fn segments_intersect(a: vec2<f32>, b: vec2<f32>, c: vec2<f32>, d: vec2<f32>) -> bool {
    let ab_c = orientation(a, b, c);
    let ab_d = orientation(a, b, d);
    let cd_a = orientation(c, d, a);
    let cd_b = orientation(c, d, b);

    if abs(ab_c) <= 0.000001 && point_on_segment(c, a, b) {
        return true;
    }
    if abs(ab_d) <= 0.000001 && point_on_segment(d, a, b) {
        return true;
    }
    if abs(cd_a) <= 0.000001 && point_on_segment(a, c, d) {
        return true;
    }
    if abs(cd_b) <= 0.000001 && point_on_segment(b, c, d) {
        return true;
    }

    return (ab_c > 0.0) != (ab_d > 0.0) && (cd_a > 0.0) != (cd_b > 0.0);
}

fn segment_intersects_rect(
    segment_start: vec2<f32>,
    segment_end: vec2<f32>,
    center: vec2<f32>,
    half_extent: vec2<f32>,
) -> bool {
    let min_corner = center - half_extent;
    let max_corner = center + half_extent;

    if point_in_rect(segment_start, min_corner, max_corner) || point_in_rect(segment_end, min_corner, max_corner) {
        return true;
    }

    let top_left = vec2<f32>(min_corner.x, min_corner.y);
    let top_right = vec2<f32>(max_corner.x, min_corner.y);
    let bottom_left = vec2<f32>(min_corner.x, max_corner.y);
    let bottom_right = vec2<f32>(max_corner.x, max_corner.y);

    return segments_intersect(segment_start, segment_end, top_left, top_right)
        || segments_intersect(segment_start, segment_end, top_right, bottom_right)
        || segments_intersect(segment_start, segment_end, bottom_right, bottom_left)
        || segments_intersect(segment_start, segment_end, bottom_left, top_left);
}

fn segment_intersects_circle(
    segment_start: vec2<f32>,
    segment_end: vec2<f32>,
    center: vec2<f32>,
    radius: f32,
) -> bool {
    let segment = segment_end - segment_start;
    let length_squared = dot(segment, segment);

    if length_squared <= 0.000001 {
        return distance(segment_start, center) <= radius;
    }

    let t = clamp(dot(center - segment_start, segment) / length_squared, 0.0, 1.0);
    let closest = segment_start + segment * t;
    return distance(closest, center) <= radius;
}

fn occlusion_multiplier(segment_start: vec2<f32>, segment_end: vec2<f32>) -> f32 {
    var multiplier = 1.0;
    let occluder_count = min(light_occluders.count.x, MAX_LIGHT_OCCLUDERS);

    for (var index = 0u; index < occluder_count; index = index + 1u) {
        let occluder = light_occluders.occluders[index];
        let kind = occluder.data0.x;
        let opacity = clamp(occluder.data0.y, 0.0, 1.0);
        let center = occluder.data1.xy;
        let half_extent_or_radius = occluder.data1.zw;
        var blocked = false;

        if kind > 0.5 && kind < 1.5 {
            blocked = segment_intersects_rect(segment_start, segment_end, center, half_extent_or_radius);
        }

        if kind > 1.5 {
            blocked = segment_intersects_circle(segment_start, segment_end, center, half_extent_or_radius.x);
        }

        if blocked {
            multiplier = multiplier * (1.0 - opacity);
        }
    }

    return clamp(multiplier, 0.0, 1.0);
}

@fragment
fn fs_light_mask(fragment: VertexOut) -> @location(0) vec4<f32> {
    let intensity = fragment.params.x;
    let kind = fragment.params.y;
    let falloff_code = fragment.params.z;
    let cone_half_angle_cos = fragment.params.w;

    if kind > 1.5 {
        return vec4<f32>(fragment.color.rgb, clamp(intensity, 0.0, 1.0));
    }

    let distance_from_light = length(fragment.local);
    if distance_from_light > 1.0 {
        discard;
    }

    var cone_factor = 1.0;
    if kind > 0.5 && distance_from_light > 0.001 {
        let angle_match = dot(normalize(fragment.local), normalize(fragment.direction));
        if angle_match < cone_half_angle_cos {
            discard;
        }

        cone_factor = smoothstep(cone_half_angle_cos, min(1.0, cone_half_angle_cos + 0.08), angle_match);
    }

    let light_world = fragment.world.xy;
    let target_world = light_world + fragment.local * fragment.world.z;
    let occlusion = occlusion_multiplier(light_world, target_world);
    let alpha = clamp(
        intensity * falloff_strength(falloff_code, distance_from_light) * cone_factor * occlusion,
        0.0,
        1.0,
    );
    return vec4<f32>(fragment.color.rgb, alpha);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 2],
}

impl Vertex {
    const ATTRIBUTES: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x2];

    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct InstanceRaw {
    offset: [f32; 2],
    scale: [f32; 2],
    color: [f32; 4],
    uv_origin: [f32; 2],
    uv_size: [f32; 2],
    rotation: [f32; 2],
}

impl InstanceRaw {
    const ATTRIBUTES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
        1 => Float32x2,
        2 => Float32x2,
        3 => Float32x4,
        4 => Float32x2,
        5 => Float32x2,
        6 => Float32x2
    ];

    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<InstanceRaw>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LightMaskRaw {
    offset: [f32; 2],
    scale: [f32; 2],
    color: [f32; 4],
    params: [f32; 4],
    direction: [f32; 2],
    world: [f32; 4],
}

impl LightMaskRaw {
    const ATTRIBUTES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
        1 => Float32x2,
        2 => Float32x2,
        3 => Float32x4,
        4 => Float32x4,
        5 => Float32x2,
        6 => Float32x4
    ];

    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<LightMaskRaw>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LightOccluderUniform {
    data0: [f32; 4],
    data1: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LightOccluderBlock {
    count: [u32; 4],
    occluders: [LightOccluderUniform; MAX_LIGHT_OCCLUDERS],
}

impl LightOccluderBlock {
    fn from_mask(mask: &PreviewGpuLightMaskBatch) -> Self {
        let mut block = Self::zeroed();
        let count = mask.occluders.len().min(MAX_LIGHT_OCCLUDERS);
        block.count = [count as u32, 0, 0, 0];

        for (index, occluder) in mask.occluders.iter().take(MAX_LIGHT_OCCLUDERS).enumerate() {
            block.occluders[index] = light_occluder_uniform(occluder);
        }

        block
    }
}

#[derive(Debug)]
enum PreviewError {
    AdapterUnavailable,
    CreateSurface(wgpu::CreateSurfaceError),
    InvalidArgs(String),
    RequestDevice(wgpu::RequestDeviceError),
    SnapshotLoad { path: PathBuf, reason: String },
    Window(winit::error::OsError),
    EventLoop(winit::error::EventLoopError),
}

impl fmt::Display for PreviewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AdapterUnavailable => write!(formatter, "no compatible GPU adapter was found"),
            Self::CreateSurface(error) => {
                write!(formatter, "failed to create GPU surface: {error}")
            }
            Self::InvalidArgs(reason) => write!(formatter, "invalid preview arguments: {reason}"),
            Self::RequestDevice(error) => {
                write!(formatter, "failed to request GPU device: {error}")
            }
            Self::SnapshotLoad { path, reason } => {
                write!(
                    formatter,
                    "failed to load preview snapshot {}: {reason}",
                    path.display()
                )
            }
            Self::Window(error) => write!(formatter, "failed to create native window: {error}"),
            Self::EventLoop(error) => write!(formatter, "native event loop failed: {error}"),
        }
    }
}

impl Error for PreviewError {}

impl From<winit::error::OsError> for PreviewError {
    fn from(error: winit::error::OsError) -> Self {
        Self::Window(error)
    }
}

impl From<winit::error::EventLoopError> for PreviewError {
    fn from(error: winit::error::EventLoopError) -> Self {
        Self::EventLoop(error)
    }
}

impl From<wgpu::CreateSurfaceError> for PreviewError {
    fn from(error: wgpu::CreateSurfaceError) -> Self {
        Self::CreateSurface(error)
    }
}

impl From<wgpu::RequestDeviceError> for PreviewError {
    fn from(error: wgpu::RequestDeviceError) -> Self {
        Self::RequestDevice(error)
    }
}

struct PreviewRenderer<'window> {
    scene: PreviewScene,
    lighting: PreviewLighting,
    base_camera: Camera2d,
    surface: wgpu::Surface<'window>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: PhysicalSize<u32>,
    camera: Camera2d,
    render_pipeline: wgpu::RenderPipeline,
    light_mask_pipeline: wgpu::RenderPipeline,
    atlases: HashMap<String, TextureAtlas>,
    atlas_bind_groups: HashMap<String, wgpu::BindGroup>,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    instance_buffer: wgpu::Buffer,
    light_mask_instance_buffer: wgpu::Buffer,
    light_occluder_buffer: wgpu::Buffer,
    light_occluder_bind_group: wgpu::BindGroup,
    lighting_instance_buffer: wgpu::Buffer,
    overlay_instance_buffer: wgpu::Buffer,
    index_count: u32,
    lighting_debug_overlay: bool,
}

impl<'window> PreviewRenderer<'window> {
    async fn new(
        window: &'window Window,
        scene: PreviewScene,
        base_camera: Camera2d,
        lighting: PreviewLighting,
    ) -> Result<Self, PreviewError> {
        let size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or(PreviewError::AdapterUnavailable)?;

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("tiles-preview-device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                },
                None,
            )
            .await?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .unwrap_or(capabilities.formats[0]);
        let present_mode = capabilities
            .present_modes
            .iter()
            .copied()
            .find(|mode| *mode == wgpu::PresentMode::Fifo)
            .unwrap_or(capabilities.present_modes[0]);
        let alpha_mode = capabilities.alpha_modes[0];
        let config = surface_config(size, format, present_mode, alpha_mode);
        surface.configure(&device, &config);
        let camera = camera_for_surface(base_camera, size);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("tiles-preview-shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER)),
        });
        let light_mask_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("tiles-preview-light-mask-shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(LIGHT_MASK_SHADER)),
        });
        let atlas_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("tiles-preview-atlas-bind-group-layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let atlases = preview_texture_atlases();
        let atlas_bind_groups = atlases
            .iter()
            .map(|atlas| {
                (
                    atlas.id.clone(),
                    create_preview_atlas_bind_group(
                        &device,
                        &queue,
                        &atlas_bind_group_layout,
                        atlas,
                    ),
                )
            })
            .collect::<HashMap<_, _>>();
        let atlases = atlases
            .into_iter()
            .map(|atlas| (atlas.id.clone(), atlas))
            .collect::<HashMap<_, _>>();
        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("tiles-preview-pipeline-layout"),
                bind_group_layouts: &[&atlas_bind_group_layout],
                push_constant_ranges: &[],
            });
        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("tiles-preview-render-pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::layout(), InstanceRaw::layout()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });
        let light_occluder_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("tiles-preview-light-occluder-bind-group-layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let light_mask_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("tiles-preview-light-mask-pipeline-layout"),
                bind_group_layouts: &[&light_occluder_bind_group_layout],
                push_constant_ranges: &[],
            });
        let light_mask_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("tiles-preview-light-mask-pipeline"),
            layout: Some(&light_mask_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &light_mask_shader,
                entry_point: "vs_light_mask",
                buffers: &[Vertex::layout(), LightMaskRaw::layout()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &light_mask_shader,
                entry_point: "fs_light_mask",
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("tiles-preview-quad-vertices"),
            contents: bytemuck::cast_slice(QUAD_VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("tiles-preview-quad-indices"),
            contents: bytemuck::cast_slice(QUAD_INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });
        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tiles-preview-instances"),
            size: MAX_INSTANCES * std::mem::size_of::<InstanceRaw>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let light_mask_instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tiles-preview-light-mask-instances"),
            size: MAX_INSTANCES * std::mem::size_of::<LightMaskRaw>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let light_occluder_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tiles-preview-light-occluders"),
            size: std::mem::size_of::<LightOccluderBlock>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let light_occluder_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tiles-preview-light-occluder-bind-group"),
            layout: &light_occluder_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: light_occluder_buffer.as_entire_binding(),
            }],
        });
        let lighting_instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tiles-preview-lighting-instances"),
            size: MAX_INSTANCES * std::mem::size_of::<InstanceRaw>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let overlay_instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tiles-preview-overlay-instances"),
            size: MAX_INSTANCES * std::mem::size_of::<InstanceRaw>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Ok(Self {
            scene,
            lighting,
            base_camera,
            surface,
            device,
            queue,
            config,
            size,
            camera,
            render_pipeline,
            light_mask_pipeline,
            atlases,
            atlas_bind_groups,
            vertex_buffer,
            index_buffer,
            instance_buffer,
            light_mask_instance_buffer,
            light_occluder_buffer,
            light_occluder_bind_group,
            lighting_instance_buffer,
            overlay_instance_buffer,
            index_count: QUAD_INDICES.len() as u32,
            lighting_debug_overlay: lighting_debug_overlay_enabled(),
        })
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }

        self.size = size;
        self.camera = camera_for_surface(self.base_camera, size);
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
    }

    fn render(&mut self, elapsed_seconds: f32) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let scene_instances =
            build_instances(&self.scene, &self.camera, elapsed_seconds, &self.atlases);
        let light_mask = preview_gpu_light_mask_batch(&self.lighting, &self.camera);
        let light_mask_instances = build_light_mask_instances(&light_mask);
        let light_occluder_block = LightOccluderBlock::from_mask(&light_mask);
        let lighting_instances = self
            .lighting_debug_overlay
            .then(|| build_lighting_instances(&self.lighting, &self.camera, &self.atlases));
        let overlay_instances = build_overlay_instances(
            &self.scene,
            &self.camera,
            elapsed_seconds,
            &self.atlases,
            [self.size.width as f32, self.size.height as f32],
        );
        self.queue.write_buffer(
            &self.instance_buffer,
            0,
            bytemuck::cast_slice(&scene_instances.instances),
        );
        if !light_mask_instances.is_empty() {
            self.queue.write_buffer(
                &self.light_mask_instance_buffer,
                0,
                bytemuck::cast_slice(&light_mask_instances),
            );
        }
        self.queue.write_buffer(
            &self.light_occluder_buffer,
            0,
            bytemuck::bytes_of(&light_occluder_block),
        );
        if let Some(lighting_instances) = &lighting_instances {
            self.queue.write_buffer(
                &self.lighting_instance_buffer,
                0,
                bytemuck::cast_slice(&lighting_instances.instances),
            );
        }
        self.queue.write_buffer(
            &self.overlay_instance_buffer,
            0,
            bytemuck::cast_slice(&overlay_instances.instances),
        );

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("tiles-preview-render-encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("tiles-preview-render-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.045,
                            g: 0.055,
                            b: 0.075,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.render_pipeline);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
            pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            for group in &scene_instances.groups {
                pass.set_bind_group(0, self.atlas_bind_group(&group.atlas_id), &[]);
                pass.draw_indexed(
                    0..self.index_count,
                    0,
                    group.start_instance..group.start_instance + group.instance_count,
                );
            }
        }

        if !light_mask_instances.is_empty() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("tiles-preview-light-mask-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.light_mask_pipeline);
            pass.set_bind_group(0, &self.light_occluder_bind_group, &[]);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.set_vertex_buffer(1, self.light_mask_instance_buffer.slice(..));
            pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..self.index_count, 0, 0..light_mask_instances.len() as u32);
        }

        if let Some(lighting_instances) = &lighting_instances {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("tiles-preview-lighting-overlay-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.render_pipeline);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.set_vertex_buffer(1, self.lighting_instance_buffer.slice(..));
            pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            for group in &lighting_instances.groups {
                pass.set_bind_group(0, self.atlas_bind_group(&group.atlas_id), &[]);
                pass.draw_indexed(
                    0..self.index_count,
                    0,
                    group.start_instance..group.start_instance + group.instance_count,
                );
            }
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("tiles-preview-editor-overlay-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.render_pipeline);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.set_vertex_buffer(1, self.overlay_instance_buffer.slice(..));
            pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            for group in &overlay_instances.groups {
                pass.set_bind_group(0, self.atlas_bind_group(&group.atlas_id), &[]);
                pass.draw_indexed(
                    0..self.index_count,
                    0,
                    group.start_instance..group.start_instance + group.instance_count,
                );
            }
        }

        self.queue.submit(Some(encoder.finish()));
        output.present();
        Ok(())
    }

    fn atlas_bind_group(&self, atlas_id: &str) -> &wgpu::BindGroup {
        self.atlas_bind_groups
            .get(atlas_id)
            .expect("preview atlas bind group should exist")
    }
}

fn main() -> Result<(), PreviewError> {
    let args = parse_preview_args(env::args().skip(1))?;
    pollster::block_on(run(args))
}

async fn run(args: PreviewArgs) -> Result<(), PreviewError> {
    let renderer = tiles_renderer::native_renderer_plan();
    let runtime = tiles_runtime::native_runtime_boundary();
    let snapshot = match &args.snapshot_path {
        Some(path) => load_preview_snapshot(path)?,
        None => preview_snapshot(&default_preview_scene(), 0.0),
    };
    let scene = snapshot.scene;
    let camera = snapshot.camera;
    let lighting = snapshot.lighting.clone();

    println!("Tiles Engine native preview");
    println!("renderer: {}", renderer.backend_summary());
    println!("preview: {}", renderer.preview_strategy);
    println!("runtime: {}", runtime.game_loop_owner);
    println!(
        "snapshot: schema {}, source {}, {} scene instances, {} overlay instances, {} lights",
        snapshot.schema_version,
        snapshot.source,
        snapshot.scene_batch.instances.len(),
        snapshot.editor_overlay_batch.instances.len(),
        lighting.lights.len()
    );
    println!(
        "scene: {}x{} tile grid with animated sprite",
        scene.grid.columns, scene.grid.rows
    );
    println!(
        "camera: {:.2}x{:.2} world viewport, zoom {:.2}",
        camera.viewport_size[0], camera.viewport_size[1], camera.zoom
    );
    println!(
        "lighting: ambient {:.2}, {} enabled light(s), {} occluder(s), {} probe(s)",
        lighting.ambient_intensity,
        lighting.enabled_light_count(),
        lighting.occluders.len(),
        lighting.probes.len()
    );
    println!(
        "lighting renderer: GPU light-mask pass{}",
        if lighting_debug_overlay_enabled() {
            " with debug overlay"
        } else {
            ""
        }
    );
    let startup_light_mask = preview_gpu_light_mask_batch(&lighting, &camera);
    println!(
        "lighting occlusion: {} GPU occluder(s), max {}",
        startup_light_mask.occluders.len().min(MAX_LIGHT_OCCLUDERS),
        MAX_LIGHT_OCCLUDERS
    );
    for probe in &lighting.probes {
        println!(
            "lighting probe {} at ({:.2}, {:.2}) total {:.2} direct {:.2}",
            probe.id, probe.position[0], probe.position[1], probe.total_level, probe.direct_level
        );
    }
    for diagnostic in &startup_light_mask.probe_diagnostics {
        println!(
            "lighting probe diagnostic {} renderer total {:.2} direct {:.2}, runtime total {:.2} direct {:.2}, delta total {:.2} direct {:.2}",
            diagnostic.id,
            diagnostic.renderer_total_level,
            diagnostic.renderer_direct_level,
            diagnostic.expected_total_level,
            diagnostic.expected_direct_level,
            diagnostic.total_delta,
            diagnostic.direct_delta
        );
    }

    let event_loop = EventLoop::new()?;
    let window = WindowBuilder::new()
        .with_title(WINDOW_TITLE)
        .with_inner_size(LogicalSize::new(
            DEFAULT_WINDOW_WIDTH,
            DEFAULT_WINDOW_HEIGHT,
        ))
        .build(&event_loop)?;
    let window: &'static Window = Box::leak(Box::new(window));
    let mut renderer = PreviewRenderer::new(window, scene, camera, lighting).await?;
    let start_time = Instant::now();
    let mut rendered_frames = 0_u32;

    event_loop.run(move |event, target| {
        target.set_control_flow(ControlFlow::Poll);

        match event {
            Event::WindowEvent { event, window_id } if window_id == window.id() => match event {
                WindowEvent::CloseRequested => target.exit(),
                WindowEvent::Resized(size) => renderer.resize(size),
                WindowEvent::RedrawRequested => {
                    let elapsed_seconds = start_time.elapsed().as_secs_f32();

                    match renderer.render(elapsed_seconds) {
                        Ok(()) => {
                            rendered_frames += 1;

                            if args
                                .frame_limit
                                .is_some_and(|limit| rendered_frames >= limit)
                            {
                                target.exit();
                            }
                        }
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            renderer.resize(renderer.size)
                        }
                        Err(wgpu::SurfaceError::OutOfMemory) => target.exit(),
                        Err(wgpu::SurfaceError::Timeout) => {}
                    }
                }
                _ => {}
            },
            Event::AboutToWait => window.request_redraw(),
            _ => {}
        }
    })?;

    Ok(())
}

fn surface_config(
    size: PhysicalSize<u32>,
    format: wgpu::TextureFormat,
    present_mode: wgpu::PresentMode,
    alpha_mode: wgpu::CompositeAlphaMode,
) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: size.width.max(1),
        height: size.height.max(1),
        present_mode,
        alpha_mode,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    }
}

fn build_instances(
    scene: &PreviewScene,
    camera: &Camera2d,
    elapsed_seconds: f32,
    atlases: &HashMap<String, TextureAtlas>,
) -> RenderInstanceGroups {
    build_batch_instances(
        &preview_sprite_batch(scene, elapsed_seconds),
        camera,
        atlases,
    )
}

fn build_lighting_instances(
    lighting: &PreviewLighting,
    camera: &Camera2d,
    atlases: &HashMap<String, TextureAtlas>,
) -> RenderInstanceGroups {
    build_batch_instances(&preview_lighting_overlay_batch(lighting), camera, atlases)
}

fn build_light_mask_instances(mask: &PreviewGpuLightMaskBatch) -> Vec<LightMaskRaw> {
    let mut instances = Vec::with_capacity(mask.lights.len() + 1);

    if mask.ambient_intensity > 0.0 {
        instances.push(LightMaskRaw {
            offset: [0.0, 0.0],
            scale: [2.0, 2.0],
            color: [
                mask.ambient_color[0],
                mask.ambient_color[1],
                mask.ambient_color[2],
                1.0,
            ],
            params: [mask.ambient_intensity, 2.0, 0.0, -1.0],
            direction: [1.0, 0.0],
            world: [0.0, 0.0, 0.0, 0.0],
        });
    }

    instances.extend(mask.lights.iter().map(light_mask_raw));
    instances
}

fn light_mask_raw(light: &PreviewGpuLightMaskInstance) -> LightMaskRaw {
    LightMaskRaw {
        offset: light.center_clip,
        scale: light.quad_scale_clip,
        color: [light.color[0], light.color[1], light.color[2], 1.0],
        params: [
            light.intensity,
            light_mask_kind_code(light.kind),
            light_mask_falloff_code(light.falloff),
            light.cone_half_angle_cos,
        ],
        direction: light.direction_unit,
        world: [
            light.center_world[0],
            light.center_world[1],
            light.radius_world,
            0.0,
        ],
    }
}

fn light_mask_kind_code(kind: PreviewGpuLightMaskKind) -> f32 {
    match kind {
        PreviewGpuLightMaskKind::Point => 0.0,
        PreviewGpuLightMaskKind::Cone => 1.0,
    }
}

fn light_mask_falloff_code(falloff: PreviewLightFalloff) -> f32 {
    match falloff {
        PreviewLightFalloff::Linear => 0.0,
        PreviewLightFalloff::Smooth => 1.0,
        PreviewLightFalloff::InverseSquared => 2.0,
    }
}

fn light_occluder_uniform(occluder: &PreviewGpuLightOccluderInstance) -> LightOccluderUniform {
    LightOccluderUniform {
        data0: [
            light_occluder_kind_code(occluder.kind),
            occluder.opacity,
            0.0,
            0.0,
        ],
        data1: [
            occluder.center_world[0],
            occluder.center_world[1],
            occluder.half_extent_or_radius[0],
            occluder.half_extent_or_radius[1],
        ],
    }
}

fn light_occluder_kind_code(kind: PreviewGpuLightOccluderKind) -> f32 {
    match kind {
        PreviewGpuLightOccluderKind::Rect => 1.0,
        PreviewGpuLightOccluderKind::Circle => 2.0,
    }
}

fn lighting_debug_overlay_enabled() -> bool {
    env::var("TILES_PREVIEW_LIGHTING_DEBUG")
        .map(|value| matches!(value.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
        .unwrap_or(false)
}

fn build_overlay_instances(
    scene: &PreviewScene,
    camera: &Camera2d,
    elapsed_seconds: f32,
    atlases: &HashMap<String, TextureAtlas>,
    surface_size: [f32; 2],
) -> RenderInstanceGroups {
    let mut batch = preview_editor_overlay_batch(scene, elapsed_seconds);
    let text_batch = preview_editor_text_label_batch(scene, elapsed_seconds)
        .to_sprite_batch(OverlayTextLayoutContext {
            camera: *camera,
            surface_size,
        })
        .expect("preview editor text labels should convert");

    batch.instances.extend(text_batch.instances);
    build_batch_instances(&batch, camera, atlases)
}

struct RenderInstanceGroups {
    instances: Vec<InstanceRaw>,
    groups: Vec<RenderInstanceGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RenderInstanceGroup {
    atlas_id: String,
    start_instance: u32,
    instance_count: u32,
}

fn build_batch_instances(
    batch: &SpriteBatch,
    camera: &Camera2d,
    atlases: &HashMap<String, TextureAtlas>,
) -> RenderInstanceGroups {
    let mut instances = Vec::new();
    let mut groups = Vec::new();

    for group in batch.atlas_groups_in_draw_order() {
        let atlas = atlases
            .get(&group.atlas_id)
            .expect("preview atlas metadata should exist");
        let start_instance = instances.len() as u32;

        for instance in group.instances {
            let clip_size = camera.world_size_to_clip(instance.size);

            instances.push(InstanceRaw {
                offset: camera.world_to_clip(instance.position),
                scale: [
                    if instance.flip_x {
                        -clip_size[0]
                    } else {
                        clip_size[0]
                    },
                    if instance.flip_y {
                        -clip_size[1]
                    } else {
                        clip_size[1]
                    },
                ],
                color: instance.tint,
                uv_origin: uv_origin(instance.source.source_rect, &atlas),
                uv_size: uv_size(instance.source.source_rect, &atlas),
                rotation: [
                    instance.rotation_radians.cos(),
                    instance.rotation_radians.sin(),
                ],
            });
        }

        groups.push(RenderInstanceGroup {
            atlas_id: group.atlas_id,
            start_instance,
            instance_count: instances.len() as u32 - start_instance,
        });
    }

    RenderInstanceGroups { instances, groups }
}

fn camera_for_surface(base_camera: Camera2d, size: PhysicalSize<u32>) -> Camera2d {
    let mut camera = base_camera;
    let width = size.width.max(1) as f32;
    let height = size.height.max(1) as f32;
    camera.viewport_size[0] = camera.viewport_size[1] * (width / height);
    camera
}

fn create_preview_atlas_bind_group(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    atlas: &TextureAtlas,
) -> wgpu::BindGroup {
    let size = wgpu::Extent3d {
        width: atlas.size.width,
        height: atlas.size.height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("tiles-preview-generated-atlas"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let pixels = preview_atlas_pixels(atlas);
    queue.write_texture(
        wgpu::ImageCopyTexture {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &pixels,
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(4 * atlas.size.width),
            rows_per_image: Some(atlas.size.height),
        },
        size,
    );

    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("tiles-preview-atlas-sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu_filter_mode(atlas.sampling.magnify_filter),
        min_filter: wgpu_filter_mode(atlas.sampling.minify_filter),
        mipmap_filter: wgpu_filter_mode(atlas.sampling.mipmap_filter),
        ..Default::default()
    });

    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("tiles-preview-atlas-bind-group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    })
}

fn wgpu_filter_mode(filter: TextureFilterMode) -> wgpu::FilterMode {
    match filter {
        TextureFilterMode::Nearest => wgpu::FilterMode::Nearest,
        TextureFilterMode::Linear => wgpu::FilterMode::Linear,
    }
}

fn preview_atlas_pixels(atlas: &TextureAtlas) -> Vec<u8> {
    if atlas.id == PREVIEW_TEXT_ATLAS_ID {
        return preview_text_atlas_pixels();
    }

    let mut pixels = vec![255; atlas.size.width as usize * atlas.size.height as usize * 4];
    let colors = [
        ("tile.checker.a", [215, 242, 206, 255]),
        ("tile.checker.b", [152, 215, 184, 255]),
        ("sprite.hero.placeholder", [245, 104, 78, 255]),
        ("overlay.selection", [255, 255, 255, 255]),
    ];

    for sprite in &atlas.sprites {
        let color = colors
            .iter()
            .find_map(|(id, color)| (*id == sprite.id).then_some(*color))
            .unwrap_or([255, 255, 255, 255]);

        for y in sprite.source_rect.y..sprite.source_rect.y + sprite.source_rect.height {
            for x in sprite.source_rect.x..sprite.source_rect.x + sprite.source_rect.width {
                let index = ((y * atlas.size.width + x) * 4) as usize;
                pixels[index..index + 4].copy_from_slice(&color);
            }
        }
    }

    pixels
}

fn uv_origin(rect: Option<TextureRect>, atlas: &TextureAtlas) -> [f32; 2] {
    let Some(rect) = rect else {
        return [0.0, 0.0];
    };

    [
        rect.x as f32 / atlas.size.width as f32,
        rect.y as f32 / atlas.size.height as f32,
    ]
}

fn uv_size(rect: Option<TextureRect>, atlas: &TextureAtlas) -> [f32; 2] {
    let Some(rect) = rect else {
        return [1.0, 1.0];
    };

    [
        rect.width as f32 / atlas.size.width as f32,
        rect.height as f32 / atlas.size.height as f32,
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PreviewArgs {
    frame_limit: Option<u32>,
    snapshot_path: Option<PathBuf>,
}

fn parse_preview_args(args: impl IntoIterator<Item = String>) -> Result<PreviewArgs, PreviewError> {
    let mut parsed = PreviewArgs {
        frame_limit: None,
        snapshot_path: None,
    };
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--smoke-test" => parsed.frame_limit = Some(3),
            "--frames" => {
                let Some(value) = args.next() else {
                    return Err(PreviewError::InvalidArgs(
                        "--frames requires a positive integer".to_string(),
                    ));
                };
                parsed.frame_limit = Some(value.parse().map_err(|_| {
                    PreviewError::InvalidArgs(format!("invalid frame count '{value}'"))
                })?);
            }
            "--snapshot" => {
                let Some(path) = args.next() else {
                    return Err(PreviewError::InvalidArgs(
                        "--snapshot requires a JSON file path".to_string(),
                    ));
                };
                parsed.snapshot_path = Some(PathBuf::from(path));
            }
            _ => {}
        }
    }

    Ok(parsed)
}

fn load_preview_snapshot(path: &Path) -> Result<PreviewSnapshot, PreviewError> {
    let bytes = fs::read(path).map_err(|error| PreviewError::SnapshotLoad {
        path: path.to_path_buf(),
        reason: error.to_string(),
    })?;
    let snapshot: PreviewSnapshot =
        serde_json::from_slice(&bytes).map_err(|error| PreviewError::SnapshotLoad {
            path: path.to_path_buf(),
            reason: error.to_string(),
        })?;

    snapshot
        .validate()
        .map_err(|error| PreviewError::SnapshotLoad {
            path: path.to_path_buf(),
            reason: error.to_string(),
        })?;

    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_preview_args_accepts_smoke_test_and_snapshot() {
        let args = parse_preview_args([
            "--smoke-test".to_string(),
            "--snapshot".to_string(),
            "target/tiles-preview/preview-snapshot.json".to_string(),
        ])
        .expect("args should parse");

        assert_eq!(args.frame_limit, Some(3));
        assert_eq!(
            args.snapshot_path,
            Some(PathBuf::from("target/tiles-preview/preview-snapshot.json"))
        );
    }

    #[test]
    fn parse_preview_args_rejects_missing_snapshot_path() {
        let error = parse_preview_args(["--snapshot".to_string()])
            .expect_err("missing snapshot path should fail");

        assert!(matches!(error, PreviewError::InvalidArgs(_)));
    }

    #[test]
    fn load_preview_snapshot_reads_and_validates_json() {
        let path = std::env::temp_dir().join(format!(
            "tiles-preview-snapshot-{}.json",
            std::process::id()
        ));
        let snapshot = preview_snapshot(&default_preview_scene(), 0.0);
        let json = serde_json::to_vec_pretty(&snapshot).expect("snapshot should serialize");

        fs::write(&path, json).expect("snapshot fixture should write");
        let loaded = load_preview_snapshot(&path).expect("snapshot should load");
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.schema_version, snapshot.schema_version);
        assert_eq!(loaded.scene, snapshot.scene);
        assert_eq!(
            loaded.scene_batch.instances.len(),
            snapshot.scene_batch.instances.len()
        );
        assert_eq!(loaded.lighting.lights.len(), snapshot.lighting.lights.len());
    }

    #[test]
    fn build_lighting_instances_uses_overlay_atlas() {
        let snapshot = preview_snapshot(&default_preview_scene(), 0.0);
        let atlases = preview_texture_atlases()
            .into_iter()
            .map(|atlas| (atlas.id.clone(), atlas))
            .collect::<HashMap<_, _>>();

        let groups = build_lighting_instances(&snapshot.lighting, &snapshot.camera, &atlases);

        assert_eq!(groups.instances.len(), 13);
        assert!(groups
            .groups
            .iter()
            .all(|group| group.atlas_id == "preview.overlay"));
    }

    #[test]
    fn build_light_mask_instances_encodes_ambient_point_and_cone() {
        let snapshot = preview_snapshot(&default_preview_scene(), 0.0);
        let mask = preview_gpu_light_mask_batch(&snapshot.lighting, &snapshot.camera);
        let instances = build_light_mask_instances(&mask);

        assert_eq!(instances.len(), 3);
        assert_eq!(instances[0].scale, [2.0, 2.0]);
        assert_eq!(instances[0].params[1], 2.0);

        let point = instances
            .iter()
            .find(|instance| instance.params[1] == 0.0)
            .expect("point light raw instance should exist");
        assert!(point.scale[0] > 0.0);
        assert_eq!(point.params[2], 1.0);
        assert!(point.world[2] > 0.0);

        let cone = instances
            .iter()
            .find(|instance| instance.params[1] == 1.0)
            .expect("cone light raw instance should exist");
        assert_eq!(cone.direction, [1.0, 0.0]);
        assert!(cone.params[3] > 0.9);
        assert_eq!(cone.world[0], -0.48);
    }

    #[test]
    fn light_occluder_block_encodes_rect_and_circle_budget() {
        let snapshot = preview_snapshot(&default_preview_scene(), 0.0);
        let mask = preview_gpu_light_mask_batch(&snapshot.lighting, &snapshot.camera);
        let block = LightOccluderBlock::from_mask(&mask);

        assert_eq!(block.count[0], 2);
        assert_eq!(block.occluders[0].data0[0], 1.0);
        assert_eq!(block.occluders[0].data0[1], 0.8);
        assert_eq!(block.occluders[1].data0[0], 2.0);
        assert_eq!(block.occluders[1].data0[1], 0.75);
    }

    #[test]
    fn build_overlay_instances_includes_text_atlas_group() {
        let snapshot = preview_snapshot(&default_preview_scene(), 0.0);
        let atlases = preview_texture_atlases()
            .into_iter()
            .map(|atlas| (atlas.id.clone(), atlas))
            .collect::<HashMap<_, _>>();

        let groups = build_overlay_instances(
            &snapshot.scene,
            &snapshot.camera,
            0.0,
            &atlases,
            [960.0, 640.0],
        );

        assert!(groups
            .groups
            .iter()
            .any(|group| group.atlas_id == PREVIEW_TEXT_ATLAS_ID));
    }

    #[test]
    fn build_batch_instances_encodes_sprite_rotation() {
        let batch = tiles_renderer::OverlayPrimitiveBatch {
            id: "test.overlay".to_string(),
            primitives: vec![tiles_renderer::OverlayPrimitive {
                id: "test.diagonal".to_string(),
                shape: tiles_renderer::OverlayPrimitiveShape::Line {
                    start: [0.0, 0.0],
                    end: [1.0, 1.0],
                    thickness: 0.1,
                },
                style: tiles_renderer::OverlayStyle {
                    color: [1.0, 1.0, 1.0, 1.0],
                    layer: 1,
                    depth: 0.0,
                },
            }],
        }
        .to_sprite_batch()
        .expect("diagonal line should convert");
        let atlases = preview_texture_atlases()
            .into_iter()
            .map(|atlas| (atlas.id.clone(), atlas))
            .collect::<HashMap<_, _>>();
        let groups = build_batch_instances(
            &batch,
            &preview_snapshot(&default_preview_scene(), 0.0).camera,
            &atlases,
        );

        assert!((groups.instances[0].rotation[0] - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.0001);
        assert!((groups.instances[0].rotation[1] - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.0001);
    }
}
