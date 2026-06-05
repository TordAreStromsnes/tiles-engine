use std::{error::Error, fmt};

use serde::{Deserialize, Serialize};

pub const SPRITE_BATCH_SCHEMA_VERSION: u32 = 0;
pub const PREVIEW_SNAPSHOT_SCHEMA_VERSION: u32 = 0;
pub const PREVIEW_OVERLAY_ATLAS_ID: &str = "preview.overlay";
pub const PREVIEW_OVERLAY_SPRITE_ID: &str = "overlay.selection";
pub const PREVIEW_TEXT_ATLAS_ID: &str = "preview.overlay.text";
pub const PREVIEW_TEXT_GLYPH_WIDTH: u32 = 5;
pub const PREVIEW_TEXT_GLYPH_HEIGHT: u32 = 7;
pub const PREVIEW_TEXT_GLYPH_PADDING: u32 = 1;
pub const PREVIEW_TEXT_MAX_CHARS: usize = 64;
pub const PREVIEW_SDF_TEXT_ATLAS_ID: &str = "preview.overlay.text.sdf";
pub const PREVIEW_SDF_TEXT_GLYPH_SIZE: u32 = 16;
pub const PREVIEW_SDF_TEXT_GLYPH_PADDING: u32 = 2;
pub const PREVIEW_SDF_TEXT_SPREAD_PIXELS: f32 = 4.0;
const PREVIEW_TEXT_SUPPORTED_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .,:;!?-_/#()[]+";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeRendererPlan {
    pub backend: RenderBackend,
    pub preview_strategy: String,
    pub owns_gpu: bool,
    pub capabilities: Vec<RenderCapability>,
    pub constraints: Vec<RendererConstraint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RenderBackend {
    NativeGpu { api: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderCapability {
    SpriteBatching,
    TileMaps,
    Cameras,
    EditorOverlays,
    NativePreviewWindow,
    GpuLightMaskPreview,
    LightingPlanned,
    ParticlesPlanned,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RendererConstraint {
    NativeSurfaceOwnsGpuLifecycle,
    EditorSendsSerializableSceneData,
    EmbeddedViewportDeferred,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camera2d {
    pub position: [f32; 2],
    pub viewport_size: [f32; 2],
    pub zoom: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteBatch {
    pub schema_version: u32,
    pub id: String,
    pub instances: Vec<SpriteInstance>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteAtlasBatchGroup {
    pub atlas_id: String,
    pub instances: Vec<SpriteInstance>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteInstance {
    pub id: String,
    pub source: SpriteSourceRef,
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub layer: i32,
    pub depth: f32,
    pub tint: [f32; 4],
    pub flip_x: bool,
    pub flip_y: bool,
    #[serde(default)]
    pub rotation_radians: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteSourceRef {
    pub atlas_id: String,
    pub sprite_id: String,
    pub source_rect: Option<TextureRect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureAtlas {
    pub id: String,
    pub size: TextureSize,
    #[serde(default)]
    pub sampling: TextureSampling,
    pub sprites: Vec<TextureAtlasSprite>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureSampling {
    pub magnify_filter: TextureFilterMode,
    pub minify_filter: TextureFilterMode,
    pub mipmap_filter: TextureFilterMode,
}

impl TextureSampling {
    pub const fn nearest() -> Self {
        Self {
            magnify_filter: TextureFilterMode::Nearest,
            minify_filter: TextureFilterMode::Nearest,
            mipmap_filter: TextureFilterMode::Nearest,
        }
    }

    pub const fn linear() -> Self {
        Self {
            magnify_filter: TextureFilterMode::Linear,
            minify_filter: TextureFilterMode::Linear,
            mipmap_filter: TextureFilterMode::Linear,
        }
    }
}

impl Default for TextureSampling {
    fn default() -> Self {
        Self::nearest()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextureFilterMode {
    Nearest,
    Linear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureAtlasSprite {
    pub id: String,
    pub source_rect: TextureRect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayPrimitiveBatch {
    pub id: String,
    pub primitives: Vec<OverlayPrimitive>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayMeshBatch {
    pub id: String,
    pub vertices: Vec<OverlayMeshVertex>,
    pub indices: Vec<u32>,
    pub source_primitives: Vec<OverlayMeshSourcePrimitive>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayMeshVertex {
    pub position: [f32; 2],
    pub color: [f32; 4],
    pub layer: i32,
    pub depth: f32,
    pub source_order: u32,
    pub source_primitive_id: String,
    pub antialias_fringe: Option<OverlayMeshAntialiasFringe>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayMeshAntialiasFringe {
    pub distance: f32,
    pub coverage: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayMeshSourcePrimitive {
    pub id: String,
    pub bounds: OverlayMeshBounds,
    pub layer: i32,
    pub depth: f32,
    pub source_order: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayMeshBounds {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStrokeTessellationRequest {
    pub batch_id: String,
    pub primitive_id: String,
    pub points: Vec<[f32; 2]>,
    pub stroke_width: f32,
    pub color: [f32; 4],
    pub layer: i32,
    pub depth: f32,
    pub source_order: u32,
    pub cap: OverlayStrokeCap,
    pub join: OverlayStrokeJoin,
    pub miter_limit: f32,
    pub arrowheads: OverlayStrokeArrowheads,
    pub flattening_tolerance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OverlayStrokeCap {
    Butt,
    Square,
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OverlayStrokeJoin {
    Bevel,
    Miter,
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStrokeArrowheads {
    pub start: Option<OverlayArrowhead>,
    pub end: Option<OverlayArrowhead>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayArrowhead {
    pub length: f32,
    pub width: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayFillTessellationRequest {
    pub batch_id: String,
    pub primitive_id: String,
    pub points: Vec<[f32; 2]>,
    pub color: [f32; 4],
    pub layer: i32,
    pub depth: f32,
    pub source_order: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayPrimitive {
    pub id: String,
    pub shape: OverlayPrimitiveShape,
    pub style: OverlayStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OverlayPrimitiveShape {
    FilledQuad {
        center: [f32; 2],
        size: [f32; 2],
    },
    Line {
        start: [f32; 2],
        end: [f32; 2],
        thickness: f32,
    },
    RectOutline {
        center: [f32; 2],
        size: [f32; 2],
        thickness: f32,
    },
    Crosshair {
        center: [f32; 2],
        size: f32,
        thickness: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStyle {
    pub color: [f32; 4],
    pub layer: i32,
    pub depth: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayTextLabelBatch {
    pub id: String,
    pub labels: Vec<OverlayTextLabel>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayTextLabel {
    pub id: String,
    pub text: String,
    pub anchor: OverlayTextAnchor,
    pub color: [f32; 4],
    pub layer: i32,
    pub depth: f32,
    pub scale: OverlayTextScale,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OverlayTextAnchor {
    World { position: [f32; 2] },
    Screen { position: [f32; 2] },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OverlayTextScale {
    World { glyph_height: f32 },
    Screen { glyph_height_pixels: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayTextLayoutContext {
    pub camera: Camera2d,
    pub surface_size: [f32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewBitmapGlyph {
    pub character: char,
    pub sprite_id: String,
    pub source_rect: TextureRect,
    pub advance: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewSdfGlyph {
    pub character: char,
    pub sprite_id: String,
    pub source_rect: TextureRect,
    pub plane_bounds: [f32; 4],
    pub advance: f32,
    pub spread_pixels: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlaySdfTextBatch {
    pub id: String,
    pub atlas_id: String,
    pub glyphs: Vec<OverlaySdfGlyphInstance>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlaySdfGlyphInstance {
    pub id: String,
    pub character: char,
    pub source: SpriteSourceRef,
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub layer: i32,
    pub depth: f32,
    pub color: [f32; 4],
    pub spread_world: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveGizmo {
    pub id: String,
    pub selection_id: String,
    pub position: [f32; 2],
    pub axis_length: f32,
    pub handle_size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MoveGizmoAxis {
    Free,
    X,
    Y,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveGizmoDrag {
    pub screen_delta: [f32; 2],
    pub surface_size: [f32; 2],
    pub axis: MoveGizmoAxis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RotateScaleGizmo {
    pub id: String,
    pub selection_id: String,
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub handle_size: f32,
    pub rotation_handle_offset: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScaleGizmoHandle {
    NorthWest,
    NorthEast,
    SouthEast,
    SouthWest,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScaleGizmoDrag {
    pub screen_delta: [f32; 2],
    pub surface_size: [f32; 2],
    pub handle: ScaleGizmoHandle,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RotateGizmoDrag {
    pub start_screen: [f32; 2],
    pub current_screen: [f32; 2],
    pub surface_size: [f32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TransformGizmoHandle {
    MoveFree,
    MoveX,
    MoveY,
    Rotate,
    ScaleNorthWest,
    ScaleNorthEast,
    ScaleSouthEast,
    ScaleSouthWest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TransformGizmoHandleVisualState {
    Resting,
    Hovered,
    Active,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformGizmoSnapState {
    pub enabled: bool,
    pub grid_size: f32,
    pub angle_degrees: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformGizmoKeyboardModifiers {
    pub snap: bool,
    pub axis_lock: Option<MoveGizmoAxis>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TransformGizmoPointerPhase {
    Hover,
    PointerDown,
    Drag,
    PointerUp,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformGizmoPointerInput {
    pub phase: TransformGizmoPointerPhase,
    pub pointer_screen: [f32; 2],
    pub surface_size: [f32; 2],
    pub snapping: TransformGizmoSnapState,
    pub keyboard_modifiers: TransformGizmoKeyboardModifiers,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformGizmoPointerHit {
    pub world_position: [f32; 2],
    pub handle: Option<TransformGizmoHandle>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformGizmoPointerUpdate {
    pub state: TransformGizmoUxState,
    pub hit: TransformGizmoPointerHit,
    pub status_message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformGizmoUxState {
    pub selection_id: String,
    pub hovered_handle: Option<TransformGizmoHandle>,
    pub active_handle: Option<TransformGizmoHandle>,
    pub snapping: TransformGizmoSnapState,
    pub keyboard_modifiers: TransformGizmoKeyboardModifiers,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SpriteBatchValidationError {
    UnsupportedSchemaVersion { actual: u32 },
    EmptyBatchId,
    EmptyInstanceId,
    EmptyAtlasId { instance_id: String },
    EmptySpriteId { instance_id: String },
    InvalidSourceRect { instance_id: String },
    InvalidPosition { instance_id: String },
    InvalidSize { instance_id: String },
    InvalidDepth { instance_id: String },
    InvalidRotation { instance_id: String },
    InvalidTint { instance_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureAtlasValidationError {
    EmptyAtlasId,
    InvalidAtlasSize,
    EmptySpriteId,
    DuplicateSpriteId { id: String },
    InvalidSpriteRect { id: String },
    SpriteRectOutOfBounds { id: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum OverlayPrimitiveValidationError {
    EmptyBatchId,
    EmptyPrimitiveId,
    InvalidPoint { id: String },
    InvalidSize { id: String },
    InvalidThickness { id: String },
    InvalidStyleColor { id: String },
    InvalidStyleDepth { id: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum OverlayMeshValidationError {
    EmptyBatchId,
    EmptySourcePrimitiveId,
    DuplicateSourcePrimitiveId {
        id: String,
    },
    InvalidSourcePrimitiveBounds {
        id: String,
    },
    InvalidSourcePrimitiveDepth {
        id: String,
    },
    InvalidIndexCount {
        index_count: usize,
    },
    InvalidIndex {
        index_position: usize,
        index_value: u32,
        vertex_count: usize,
    },
    InvalidVertexPosition {
        vertex_index: usize,
    },
    InvalidVertexColor {
        vertex_index: usize,
    },
    InvalidVertexDepth {
        vertex_index: usize,
    },
    EmptyVertexSourcePrimitiveId {
        vertex_index: usize,
    },
    UnknownVertexSourcePrimitiveId {
        vertex_index: usize,
        source_primitive_id: String,
    },
    InvalidAntialiasFringe {
        vertex_index: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum OverlayTessellationError {
    EmptyBatchId,
    EmptyPrimitiveId,
    NotEnoughPoints { actual: usize, minimum: usize },
    InvalidPoint { point_index: usize },
    InvalidStrokeWidth,
    InvalidColor,
    InvalidDepth,
    InvalidMiterLimit,
    InvalidFlatteningTolerance,
    InvalidArrowhead { endpoint: OverlayArrowheadEndpoint },
    DegenerateSegment { segment_index: usize },
    DegeneratePolygon,
    InvalidMesh(OverlayMeshValidationError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayArrowheadEndpoint {
    Start,
    End,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OverlayTextValidationError {
    EmptyBatchId,
    EmptyLabelId,
    EmptyText { id: String },
    TextTooLong { id: String, actual: usize },
    UnsupportedCharacter { id: String, character: char },
    InvalidAnchor { id: String },
    InvalidColor { id: String },
    InvalidDepth { id: String },
    InvalidScale { id: String },
    InvalidLayoutSurface,
    InvalidLayoutCamera(Camera2dValidationError),
}

#[derive(Debug, Clone, PartialEq)]
pub enum MoveGizmoValidationError {
    EmptyGizmoId,
    EmptySelectionId,
    InvalidPosition,
    InvalidAxisLength,
    InvalidHandleSize,
    InvalidScreenDelta,
    InvalidSurfaceSize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RotateScaleGizmoValidationError {
    EmptyGizmoId,
    EmptySelectionId,
    InvalidCenter,
    InvalidSize,
    InvalidHandleSize,
    InvalidRotationHandleOffset,
    InvalidCamera,
    InvalidScreenDelta,
    InvalidPointer,
    InvalidSurfaceSize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TransformGizmoUxValidationError {
    EmptySelectionId,
    InvalidSnapGridSize,
    InvalidSnapAngle,
    EmptyErrorMessage,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TransformGizmoPointerError {
    InvalidMoveGizmo(MoveGizmoValidationError),
    InvalidRotateScaleGizmo(RotateScaleGizmoValidationError),
    InvalidCamera(Camera2dValidationError),
    InvalidUxState(TransformGizmoUxValidationError),
    InvalidPointer,
    InvalidSurfaceSize,
}

impl fmt::Display for MoveGizmoValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyGizmoId => write!(formatter, "move gizmo id cannot be empty"),
            Self::EmptySelectionId => write!(formatter, "move gizmo selection id cannot be empty"),
            Self::InvalidPosition => write!(formatter, "move gizmo position is invalid"),
            Self::InvalidAxisLength => write!(formatter, "move gizmo axis length is invalid"),
            Self::InvalidHandleSize => write!(formatter, "move gizmo handle size is invalid"),
            Self::InvalidScreenDelta => write!(formatter, "move gizmo screen delta is invalid"),
            Self::InvalidSurfaceSize => write!(formatter, "move gizmo surface size is invalid"),
        }
    }
}

impl Error for MoveGizmoValidationError {}

impl fmt::Display for RotateScaleGizmoValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyGizmoId => write!(formatter, "rotate/scale gizmo id cannot be empty"),
            Self::EmptySelectionId => {
                write!(formatter, "rotate/scale gizmo selection id cannot be empty")
            }
            Self::InvalidCenter => write!(formatter, "rotate/scale gizmo center is invalid"),
            Self::InvalidSize => write!(formatter, "rotate/scale gizmo size is invalid"),
            Self::InvalidHandleSize => {
                write!(formatter, "rotate/scale gizmo handle size is invalid")
            }
            Self::InvalidRotationHandleOffset => {
                write!(
                    formatter,
                    "rotate/scale gizmo rotation handle offset is invalid"
                )
            }
            Self::InvalidCamera => write!(formatter, "rotate/scale gizmo camera is invalid"),
            Self::InvalidScreenDelta => write!(formatter, "scale gizmo screen delta is invalid"),
            Self::InvalidPointer => write!(formatter, "rotate gizmo pointer is invalid"),
            Self::InvalidSurfaceSize => {
                write!(formatter, "transform gizmo surface size is invalid")
            }
        }
    }
}

impl Error for RotateScaleGizmoValidationError {}

impl fmt::Display for TransformGizmoUxValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySelectionId => write!(formatter, "transform gizmo selection id is empty"),
            Self::InvalidSnapGridSize => {
                write!(formatter, "transform gizmo snap grid size is invalid")
            }
            Self::InvalidSnapAngle => write!(formatter, "transform gizmo snap angle is invalid"),
            Self::EmptyErrorMessage => write!(formatter, "transform gizmo error message is empty"),
        }
    }
}

impl Error for TransformGizmoUxValidationError {}

impl fmt::Display for TransformGizmoPointerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMoveGizmo(error) => {
                write!(formatter, "move gizmo is invalid: {error}")
            }
            Self::InvalidRotateScaleGizmo(error) => {
                write!(formatter, "rotate/scale gizmo is invalid: {error}")
            }
            Self::InvalidCamera(error) => write!(formatter, "camera is invalid: {error:?}"),
            Self::InvalidUxState(error) => {
                write!(formatter, "transform gizmo state is invalid: {error}")
            }
            Self::InvalidPointer => write!(formatter, "transform pointer is invalid"),
            Self::InvalidSurfaceSize => write!(formatter, "transform surface size is invalid"),
        }
    }
}

impl Error for TransformGizmoPointerError {}

impl fmt::Display for OverlayPrimitiveValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBatchId => write!(formatter, "overlay primitive batch id cannot be empty"),
            Self::EmptyPrimitiveId => write!(formatter, "overlay primitive id cannot be empty"),
            Self::InvalidPoint { id } => {
                write!(formatter, "overlay primitive '{id}' has an invalid point")
            }
            Self::InvalidSize { id } => {
                write!(formatter, "overlay primitive '{id}' has an invalid size")
            }
            Self::InvalidThickness { id } => {
                write!(
                    formatter,
                    "overlay primitive '{id}' has an invalid thickness"
                )
            }
            Self::InvalidStyleColor { id } => {
                write!(
                    formatter,
                    "overlay primitive '{id}' has an invalid style color"
                )
            }
            Self::InvalidStyleDepth { id } => {
                write!(
                    formatter,
                    "overlay primitive '{id}' has an invalid style depth"
                )
            }
        }
    }
}

impl Error for OverlayPrimitiveValidationError {}

impl fmt::Display for OverlayMeshValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBatchId => write!(formatter, "overlay mesh batch id cannot be empty"),
            Self::EmptySourcePrimitiveId => {
                write!(formatter, "overlay mesh source primitive id cannot be empty")
            }
            Self::DuplicateSourcePrimitiveId { id } => {
                write!(formatter, "duplicate overlay mesh source primitive '{id}'")
            }
            Self::InvalidSourcePrimitiveBounds { id } => write!(
                formatter,
                "overlay mesh source primitive '{id}' has invalid bounds"
            ),
            Self::InvalidSourcePrimitiveDepth { id } => write!(
                formatter,
                "overlay mesh source primitive '{id}' has invalid depth"
            ),
            Self::InvalidIndexCount { index_count } => write!(
                formatter,
                "overlay mesh index count {index_count} is not a triangle list"
            ),
            Self::InvalidIndex {
                index_position,
                index_value,
                vertex_count,
            } => write!(
                formatter,
                "overlay mesh index {index_position} points to vertex {index_value}, but only {vertex_count} vertices exist"
            ),
            Self::InvalidVertexPosition { vertex_index } => write!(
                formatter,
                "overlay mesh vertex {vertex_index} has an invalid position"
            ),
            Self::InvalidVertexColor { vertex_index } => write!(
                formatter,
                "overlay mesh vertex {vertex_index} has an invalid color"
            ),
            Self::InvalidVertexDepth { vertex_index } => write!(
                formatter,
                "overlay mesh vertex {vertex_index} has an invalid depth"
            ),
            Self::EmptyVertexSourcePrimitiveId { vertex_index } => write!(
                formatter,
                "overlay mesh vertex {vertex_index} has an empty source primitive id"
            ),
            Self::UnknownVertexSourcePrimitiveId {
                vertex_index,
                source_primitive_id,
            } => write!(
                formatter,
                "overlay mesh vertex {vertex_index} references unknown source primitive '{source_primitive_id}'"
            ),
            Self::InvalidAntialiasFringe { vertex_index } => write!(
                formatter,
                "overlay mesh vertex {vertex_index} has invalid antialias fringe metadata"
            ),
        }
    }
}

impl Error for OverlayMeshValidationError {}

impl fmt::Display for OverlayTessellationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBatchId => write!(formatter, "overlay tessellation batch id is empty"),
            Self::EmptyPrimitiveId => {
                write!(formatter, "overlay tessellation primitive id is empty")
            }
            Self::NotEnoughPoints { actual, minimum } => write!(
                formatter,
                "overlay tessellation has {actual} points; minimum is {minimum}"
            ),
            Self::InvalidPoint { point_index } => {
                write!(
                    formatter,
                    "overlay tessellation point {point_index} is invalid"
                )
            }
            Self::InvalidStrokeWidth => {
                write!(formatter, "overlay tessellation stroke width is invalid")
            }
            Self::InvalidColor => write!(formatter, "overlay tessellation color is invalid"),
            Self::InvalidDepth => write!(formatter, "overlay tessellation depth is invalid"),
            Self::InvalidMiterLimit => {
                write!(formatter, "overlay tessellation miter limit is invalid")
            }
            Self::InvalidFlatteningTolerance => write!(
                formatter,
                "overlay tessellation flattening tolerance is invalid"
            ),
            Self::InvalidArrowhead { endpoint } => {
                write!(
                    formatter,
                    "overlay tessellation {endpoint:?} arrowhead is invalid"
                )
            }
            Self::DegenerateSegment { segment_index } => write!(
                formatter,
                "overlay tessellation segment {segment_index} is degenerate"
            ),
            Self::DegeneratePolygon => {
                write!(formatter, "overlay tessellation polygon is degenerate")
            }
            Self::InvalidMesh(error) => {
                write!(
                    formatter,
                    "overlay tessellation produced invalid mesh: {error}"
                )
            }
        }
    }
}

impl Error for OverlayTessellationError {}

impl fmt::Display for OverlayTextValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBatchId => write!(formatter, "overlay text batch id cannot be empty"),
            Self::EmptyLabelId => write!(formatter, "overlay text label id cannot be empty"),
            Self::EmptyText { id } => write!(formatter, "overlay text label '{id}' is empty"),
            Self::TextTooLong { id, actual } => write!(
                formatter,
                "overlay text label '{id}' has {actual} characters; max is {PREVIEW_TEXT_MAX_CHARS}"
            ),
            Self::UnsupportedCharacter { id, character } => write!(
                formatter,
                "overlay text label '{id}' uses unsupported character '{character}'"
            ),
            Self::InvalidAnchor { id } => {
                write!(formatter, "overlay text label '{id}' has an invalid anchor")
            }
            Self::InvalidColor { id } => {
                write!(formatter, "overlay text label '{id}' has an invalid color")
            }
            Self::InvalidDepth { id } => {
                write!(formatter, "overlay text label '{id}' has an invalid depth")
            }
            Self::InvalidScale { id } => {
                write!(formatter, "overlay text label '{id}' has an invalid scale")
            }
            Self::InvalidLayoutSurface => write!(formatter, "overlay text surface size is invalid"),
            Self::InvalidLayoutCamera(error) => {
                write!(formatter, "overlay text camera is invalid: {error:?}")
            }
        }
    }
}

impl Error for OverlayTextValidationError {}

#[derive(Debug, Clone, PartialEq)]
pub enum Camera2dValidationError {
    InvalidPosition,
    InvalidViewportSize,
    InvalidZoom,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PreviewSceneValidationError {
    InvalidGridSize,
    InvalidWorldSize,
    InvalidSpriteSize,
    InvalidSpriteColor,
    InvalidMotionPath,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PreviewSnapshotValidationError {
    UnsupportedSchemaVersion { actual: u32 },
    InvalidScene(PreviewSceneValidationError),
    InvalidCamera(Camera2dValidationError),
    InvalidSceneBatch(SpriteBatchValidationError),
    InvalidEditorOverlayBatch(SpriteBatchValidationError),
    InvalidLighting(PreviewLightingValidationError),
}

#[derive(Debug, Clone, PartialEq)]
pub enum PreviewLightingValidationError {
    InvalidAmbientColor,
    InvalidAmbientIntensity,
    EmptyLightId,
    InvalidLightPosition { id: String },
    InvalidLightDirection { id: String },
    InvalidLightConeAngle { id: String },
    InvalidLightColor { id: String },
    InvalidLightIntensity { id: String },
    InvalidLightRadius { id: String },
    EmptyOccluderId,
    InvalidOccluderPosition { id: String },
    InvalidOccluderSize { id: String },
    InvalidOccluderOpacity { id: String },
    EmptyProbeId,
    InvalidProbePosition { id: String },
    InvalidProbeLevel { id: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewScene {
    pub grid: TileGridPreview,
    pub sprite: SpritePreview,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileGridPreview {
    pub columns: u32,
    pub rows: u32,
    pub world_width: f32,
    pub world_height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpritePreview {
    pub size: [f32; 2],
    pub color: [f32; 4],
    pub path: SpriteMotionPath,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteMotionPath {
    pub horizontal_amplitude: f32,
    pub vertical_amplitude: f32,
    pub seconds_per_loop: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewLighting {
    pub ambient_color: [f32; 3],
    pub ambient_intensity: f32,
    #[serde(default)]
    pub lights: Vec<PreviewLight>,
    #[serde(default)]
    pub occluders: Vec<PreviewLightOccluder>,
    #[serde(default)]
    pub probes: Vec<PreviewLightProbe>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewLight {
    pub id: String,
    pub kind: PreviewLightKind,
    pub position: [f32; 3],
    pub direction_degrees: Option<f32>,
    pub cone_angle_degrees: Option<f32>,
    pub color: [f32; 3],
    pub intensity: f32,
    pub radius: f32,
    pub falloff: PreviewLightFalloff,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PreviewLightKind {
    Point,
    Cone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PreviewLightFalloff {
    Linear,
    Smooth,
    InverseSquared,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewGpuLightMaskBatch {
    pub ambient_color: [f32; 3],
    pub ambient_intensity: f32,
    pub lights: Vec<PreviewGpuLightMaskInstance>,
    pub occluders: Vec<PreviewGpuLightOccluderInstance>,
    pub probe_diagnostics: Vec<PreviewLightProbeDiagnostic>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewGpuLightMaskInstance {
    pub id: String,
    pub kind: PreviewGpuLightMaskKind,
    pub center_clip: [f32; 2],
    pub quad_scale_clip: [f32; 2],
    pub color: [f32; 3],
    pub intensity: f32,
    pub falloff: PreviewLightFalloff,
    pub direction_unit: [f32; 2],
    pub cone_half_angle_cos: f32,
    pub center_world: [f32; 2],
    pub radius_world: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewGpuLightMaskKind {
    Point,
    Cone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewGpuLightOccluderInstance {
    pub id: String,
    pub kind: PreviewGpuLightOccluderKind,
    pub center_world: [f32; 2],
    pub half_extent_or_radius: [f32; 2],
    pub opacity: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewGpuLightOccluderKind {
    Rect,
    Circle,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewLightProbeDiagnostic {
    pub id: String,
    pub position: [f32; 3],
    pub expected_direct_level: f32,
    pub renderer_direct_level: f32,
    pub direct_delta: f32,
    pub expected_total_level: f32,
    pub renderer_total_level: f32,
    pub total_delta: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewLightLevelSample {
    pub ambient_level: f32,
    pub direct_level: f32,
    pub total_level: f32,
    pub contributions: Vec<PreviewLightContributionSample>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewLightContributionSample {
    pub light_id: String,
    pub distance: f32,
    pub unoccluded_level: f32,
    pub level: f32,
    pub occlusion_multiplier: f32,
    pub occluded: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewLightOccluder {
    pub id: String,
    pub shape: PreviewLightOccluderShape,
    pub opacity: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PreviewLightOccluderShape {
    None,
    Rect {
        center: [f32; 3],
        width: f32,
        height: f32,
    },
    Circle {
        center: [f32; 3],
        radius: f32,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewLightProbe {
    pub id: String,
    pub position: [f32; 3],
    pub ambient_level: f32,
    pub direct_level: f32,
    pub total_level: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewSnapshot {
    pub schema_version: u32,
    pub source: String,
    pub scene: PreviewScene,
    pub camera: Camera2d,
    pub scene_batch: SpriteBatch,
    pub editor_overlay_batch: SpriteBatch,
    #[serde(default)]
    pub lighting: PreviewLighting,
}

impl fmt::Display for PreviewSceneValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGridSize => write!(formatter, "preview scene grid size is invalid"),
            Self::InvalidWorldSize => write!(formatter, "preview scene world size is invalid"),
            Self::InvalidSpriteSize => write!(formatter, "preview scene sprite size is invalid"),
            Self::InvalidSpriteColor => write!(formatter, "preview scene sprite color is invalid"),
            Self::InvalidMotionPath => write!(formatter, "preview scene motion path is invalid"),
        }
    }
}

impl Error for PreviewSceneValidationError {}

impl fmt::Display for PreviewSnapshotValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchemaVersion { actual } => write!(
                formatter,
                "preview snapshot schema version {actual} is not supported"
            ),
            Self::InvalidScene(error) => write!(formatter, "{error}"),
            Self::InvalidCamera(error) => {
                write!(formatter, "preview snapshot camera is invalid: {error:?}")
            }
            Self::InvalidSceneBatch(error) => {
                write!(
                    formatter,
                    "preview snapshot scene batch is invalid: {error:?}"
                )
            }
            Self::InvalidEditorOverlayBatch(error) => write!(
                formatter,
                "preview snapshot editor overlay batch is invalid: {error:?}"
            ),
            Self::InvalidLighting(error) => {
                write!(formatter, "preview snapshot lighting is invalid: {error:?}")
            }
        }
    }
}

impl Error for PreviewSnapshotValidationError {}

impl NativeRendererPlan {
    pub fn backend_summary(&self) -> String {
        match &self.backend {
            RenderBackend::NativeGpu { api } => format!("Native Rust GPU renderer ({api})"),
        }
    }
}

impl Default for PreviewLighting {
    fn default() -> Self {
        Self {
            ambient_color: [1.0, 1.0, 1.0],
            ambient_intensity: 0.0,
            lights: Vec::new(),
            occluders: Vec::new(),
            probes: Vec::new(),
        }
    }
}

impl PreviewLighting {
    pub fn validate(&self) -> Result<(), PreviewLightingValidationError> {
        if !is_unit_rgb(self.ambient_color) {
            return Err(PreviewLightingValidationError::InvalidAmbientColor);
        }

        if !self.ambient_intensity.is_finite() || self.ambient_intensity < 0.0 {
            return Err(PreviewLightingValidationError::InvalidAmbientIntensity);
        }

        for light in &self.lights {
            light.validate()?;
        }

        for occluder in &self.occluders {
            occluder.validate()?;
        }

        for probe in &self.probes {
            probe.validate()?;
        }

        Ok(())
    }

    pub fn enabled_light_count(&self) -> usize {
        self.lights.iter().filter(|light| light.enabled).count()
    }
}

impl PreviewGpuLightMaskBatch {
    pub fn from_lighting(lighting: &PreviewLighting, camera: &Camera2d) -> Self {
        Self {
            ambient_color: lighting.ambient_color,
            ambient_intensity: lighting.ambient_intensity.max(0.0),
            lights: lighting
                .lights
                .iter()
                .filter(|light| light.enabled)
                .map(|light| PreviewGpuLightMaskInstance::from_light(light, camera))
                .collect(),
            occluders: lighting
                .occluders
                .iter()
                .filter_map(PreviewGpuLightOccluderInstance::from_occluder)
                .collect(),
            probe_diagnostics: lighting
                .probes
                .iter()
                .map(|probe| PreviewLightProbeDiagnostic::from_probe(probe, lighting))
                .collect(),
        }
    }
}

impl PreviewGpuLightMaskInstance {
    pub fn from_light(light: &PreviewLight, camera: &Camera2d) -> Self {
        let radius = light.radius.max(0.0);
        let direction_degrees = light.direction_degrees.unwrap_or(0.0).to_radians();
        let direction_unit = [direction_degrees.cos(), direction_degrees.sin()];
        let cone_half_angle_cos =
            (light.cone_angle_degrees.unwrap_or(360.0).to_radians() * 0.5).cos();

        Self {
            id: light.id.clone(),
            kind: match light.kind {
                PreviewLightKind::Point => PreviewGpuLightMaskKind::Point,
                PreviewLightKind::Cone => PreviewGpuLightMaskKind::Cone,
            },
            center_clip: camera.world_to_clip([light.position[0], light.position[1]]),
            quad_scale_clip: camera.world_size_to_clip([radius * 2.0, radius * 2.0]),
            color: light.color,
            intensity: light.intensity.max(0.0),
            falloff: light.falloff,
            direction_unit,
            cone_half_angle_cos,
            center_world: [light.position[0], light.position[1]],
            radius_world: radius,
        }
    }
}

impl PreviewGpuLightOccluderInstance {
    pub fn from_occluder(occluder: &PreviewLightOccluder) -> Option<Self> {
        if occluder.opacity <= 0.0 {
            return None;
        }

        match occluder.shape {
            PreviewLightOccluderShape::None => None,
            PreviewLightOccluderShape::Rect {
                center,
                width,
                height,
            } => Some(Self {
                id: occluder.id.clone(),
                kind: PreviewGpuLightOccluderKind::Rect,
                center_world: [center[0], center[1]],
                half_extent_or_radius: [width.max(0.0) * 0.5, height.max(0.0) * 0.5],
                opacity: clamp_unit(occluder.opacity),
            }),
            PreviewLightOccluderShape::Circle { center, radius } => Some(Self {
                id: occluder.id.clone(),
                kind: PreviewGpuLightOccluderKind::Circle,
                center_world: [center[0], center[1]],
                half_extent_or_radius: [radius.max(0.0), radius.max(0.0)],
                opacity: clamp_unit(occluder.opacity),
            }),
        }
    }
}

impl PreviewLightProbeDiagnostic {
    pub fn from_probe(probe: &PreviewLightProbe, lighting: &PreviewLighting) -> Self {
        let renderer_sample = preview_light_level_at(lighting, probe.position);

        Self {
            id: probe.id.clone(),
            position: probe.position,
            expected_direct_level: probe.direct_level,
            renderer_direct_level: renderer_sample.direct_level,
            direct_delta: (probe.direct_level - renderer_sample.direct_level).abs(),
            expected_total_level: probe.total_level,
            renderer_total_level: renderer_sample.total_level,
            total_delta: (probe.total_level - renderer_sample.total_level).abs(),
        }
    }
}

pub fn preview_gpu_light_mask_batch(
    lighting: &PreviewLighting,
    camera: &Camera2d,
) -> PreviewGpuLightMaskBatch {
    PreviewGpuLightMaskBatch::from_lighting(lighting, camera)
}

pub fn preview_light_level_at(
    lighting: &PreviewLighting,
    position: [f32; 3],
) -> PreviewLightLevelSample {
    let ambient_level = clamp_unit(lighting.ambient_intensity);
    let contributions = lighting
        .lights
        .iter()
        .filter_map(|light| preview_light_contribution(light, position, &lighting.occluders))
        .collect::<Vec<_>>();
    let direct_level = clamp_unit(
        contributions
            .iter()
            .map(|contribution| contribution.level)
            .sum::<f32>(),
    );

    PreviewLightLevelSample {
        ambient_level,
        direct_level,
        total_level: clamp_unit(ambient_level + direct_level),
        contributions,
    }
}

fn preview_light_contribution(
    light: &PreviewLight,
    target: [f32; 3],
    occluders: &[PreviewLightOccluder],
) -> Option<PreviewLightContributionSample> {
    if !light.enabled || !light.radius.is_finite() || light.radius <= 0.0 {
        return None;
    }

    let distance = distance_2d(light.position, target);
    if distance > light.radius || !target_is_inside_light_cone(light, target) {
        return None;
    }

    let unoccluded_level = light.intensity.max(0.0)
        * preview_query_falloff_strength(light.falloff, distance, light.radius);
    let occlusion_multiplier = preview_occlusion_multiplier_between(
        [light.position[0], light.position[1]],
        [target[0], target[1]],
        occluders,
    );
    let level = clamp_unit(unoccluded_level * occlusion_multiplier);

    Some(PreviewLightContributionSample {
        light_id: light.id.clone(),
        distance,
        unoccluded_level: clamp_unit(unoccluded_level),
        level,
        occlusion_multiplier,
        occluded: occlusion_multiplier < 1.0,
    })
}

fn target_is_inside_light_cone(light: &PreviewLight, target: [f32; 3]) -> bool {
    let Some(direction_degrees) = light.direction_degrees else {
        return true;
    };
    let Some(cone_angle_degrees) = light.cone_angle_degrees else {
        return true;
    };

    let target_angle = angle_degrees(
        [light.position[0], light.position[1]],
        [target[0], target[1]],
    );
    angle_delta_degrees(direction_degrees, target_angle) <= cone_angle_degrees * 0.5
}

fn preview_query_falloff_strength(falloff: PreviewLightFalloff, distance: f32, radius: f32) -> f32 {
    let normalized = (distance / radius).clamp(0.0, 1.0);
    let remaining = 1.0 - normalized;

    match falloff {
        PreviewLightFalloff::Linear => remaining,
        PreviewLightFalloff::Smooth => remaining * remaining * (3.0 - 2.0 * remaining),
        PreviewLightFalloff::InverseSquared => remaining / (1.0 + normalized * normalized * 8.0),
    }
}

fn preview_occlusion_multiplier_between(
    from: [f32; 2],
    to: [f32; 2],
    occluders: &[PreviewLightOccluder],
) -> f32 {
    occluders
        .iter()
        .filter(|occluder| preview_occluder_intersects_segment(occluder, from, to))
        .fold(1.0, |multiplier, occluder| {
            multiplier * (1.0 - clamp_unit(occluder.opacity))
        })
}

fn preview_occluder_intersects_segment(
    occluder: &PreviewLightOccluder,
    from: [f32; 2],
    to: [f32; 2],
) -> bool {
    match occluder.shape {
        PreviewLightOccluderShape::None => false,
        PreviewLightOccluderShape::Rect {
            center,
            width,
            height,
        } => segment_intersects_rect(from, to, [center[0], center[1]], width, height),
        PreviewLightOccluderShape::Circle { center, radius } => {
            segment_intersects_circle(from, to, [center[0], center[1]], radius)
        }
    }
}

fn segment_intersects_rect(
    from: [f32; 2],
    to: [f32; 2],
    center: [f32; 2],
    width: f32,
    height: f32,
) -> bool {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return false;
    }

    let half_width = width * 0.5;
    let half_height = height * 0.5;
    let min = [center[0] - half_width, center[1] - half_height];
    let max = [center[0] + half_width, center[1] + half_height];

    if point_in_rect_2d(from, min, max) || point_in_rect_2d(to, min, max) {
        return true;
    }

    let top_left = [min[0], min[1]];
    let top_right = [max[0], min[1]];
    let bottom_left = [min[0], max[1]];
    let bottom_right = [max[0], max[1]];

    segments_intersect(from, to, top_left, top_right)
        || segments_intersect(from, to, top_right, bottom_right)
        || segments_intersect(from, to, bottom_right, bottom_left)
        || segments_intersect(from, to, bottom_left, top_left)
}

fn segment_intersects_circle(from: [f32; 2], to: [f32; 2], center: [f32; 2], radius: f32) -> bool {
    radius.is_finite() && radius > 0.0 && distance_to_segment(center, from, to) <= radius
}

fn point_in_rect_2d(point: [f32; 2], min: [f32; 2], max: [f32; 2]) -> bool {
    point[0] >= min[0] && point[0] <= max[0] && point[1] >= min[1] && point[1] <= max[1]
}

fn segments_intersect(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let ab_c = orientation(a, b, c);
    let ab_d = orientation(a, b, d);
    let cd_a = orientation(c, d, a);
    let cd_b = orientation(c, d, b);

    if ab_c.abs() <= f32::EPSILON && point_on_segment(c, a, b) {
        return true;
    }
    if ab_d.abs() <= f32::EPSILON && point_on_segment(d, a, b) {
        return true;
    }
    if cd_a.abs() <= f32::EPSILON && point_on_segment(a, c, d) {
        return true;
    }
    if cd_b.abs() <= f32::EPSILON && point_on_segment(b, c, d) {
        return true;
    }

    (ab_c > 0.0) != (ab_d > 0.0) && (cd_a > 0.0) != (cd_b > 0.0)
}

fn orientation(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn point_on_segment(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> bool {
    point[0] >= start[0].min(end[0])
        && point[0] <= start[0].max(end[0])
        && point[1] >= start[1].min(end[1])
        && point[1] <= start[1].max(end[1])
}

fn angle_degrees(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees()
}

fn angle_delta_degrees(left: f32, right: f32) -> f32 {
    ((left - right + 180.0).rem_euclid(360.0) - 180.0).abs()
}

fn distance_2d(left: [f32; 3], right: [f32; 3]) -> f32 {
    let dx = left[0] - right[0];
    let dy = left[1] - right[1];

    (dx * dx + dy * dy).sqrt()
}

fn clamp_unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl PreviewLight {
    pub fn point(
        id: impl Into<String>,
        position: [f32; 3],
        color: [f32; 3],
        intensity: f32,
        radius: f32,
        falloff: PreviewLightFalloff,
    ) -> Self {
        Self {
            id: id.into(),
            kind: PreviewLightKind::Point,
            position,
            direction_degrees: None,
            cone_angle_degrees: None,
            color,
            intensity,
            radius,
            falloff,
            enabled: true,
        }
    }

    pub fn cone(
        id: impl Into<String>,
        position: [f32; 3],
        direction_degrees: f32,
        cone_angle_degrees: f32,
        color: [f32; 3],
        intensity: f32,
        radius: f32,
        falloff: PreviewLightFalloff,
    ) -> Self {
        Self {
            id: id.into(),
            kind: PreviewLightKind::Cone,
            position,
            direction_degrees: Some(direction_degrees),
            cone_angle_degrees: Some(cone_angle_degrees),
            color,
            intensity,
            radius,
            falloff,
            enabled: true,
        }
    }

    pub fn validate(&self) -> Result<(), PreviewLightingValidationError> {
        if self.id.trim().is_empty() {
            return Err(PreviewLightingValidationError::EmptyLightId);
        }

        if !is_finite_point3(self.position) {
            return Err(PreviewLightingValidationError::InvalidLightPosition {
                id: self.id.clone(),
            });
        }

        if !is_unit_rgb(self.color) {
            return Err(PreviewLightingValidationError::InvalidLightColor {
                id: self.id.clone(),
            });
        }

        if !self.intensity.is_finite() || self.intensity < 0.0 {
            return Err(PreviewLightingValidationError::InvalidLightIntensity {
                id: self.id.clone(),
            });
        }

        if !self.radius.is_finite() || self.radius <= 0.0 {
            return Err(PreviewLightingValidationError::InvalidLightRadius {
                id: self.id.clone(),
            });
        }

        if self
            .direction_degrees
            .is_some_and(|direction| !direction.is_finite())
        {
            return Err(PreviewLightingValidationError::InvalidLightDirection {
                id: self.id.clone(),
            });
        }

        if self
            .cone_angle_degrees
            .is_some_and(|angle| !angle.is_finite() || angle <= 0.0 || angle > 360.0)
        {
            return Err(PreviewLightingValidationError::InvalidLightConeAngle {
                id: self.id.clone(),
            });
        }

        if self.kind == PreviewLightKind::Cone
            && (self.direction_degrees.is_none() || self.cone_angle_degrees.is_none())
        {
            return Err(PreviewLightingValidationError::InvalidLightConeAngle {
                id: self.id.clone(),
            });
        }

        Ok(())
    }
}

impl PreviewLightOccluder {
    pub fn validate(&self) -> Result<(), PreviewLightingValidationError> {
        if self.id.trim().is_empty() {
            return Err(PreviewLightingValidationError::EmptyOccluderId);
        }

        if !self.opacity.is_finite() || !(0.0..=1.0).contains(&self.opacity) {
            return Err(PreviewLightingValidationError::InvalidOccluderOpacity {
                id: self.id.clone(),
            });
        }

        match self.shape {
            PreviewLightOccluderShape::None => {}
            PreviewLightOccluderShape::Rect {
                center,
                width,
                height,
            } => {
                if !is_finite_point3(center) {
                    return Err(PreviewLightingValidationError::InvalidOccluderPosition {
                        id: self.id.clone(),
                    });
                }

                if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
                    return Err(PreviewLightingValidationError::InvalidOccluderSize {
                        id: self.id.clone(),
                    });
                }
            }
            PreviewLightOccluderShape::Circle { center, radius } => {
                if !is_finite_point3(center) {
                    return Err(PreviewLightingValidationError::InvalidOccluderPosition {
                        id: self.id.clone(),
                    });
                }

                if !radius.is_finite() || radius <= 0.0 {
                    return Err(PreviewLightingValidationError::InvalidOccluderSize {
                        id: self.id.clone(),
                    });
                }
            }
        }

        Ok(())
    }
}

impl PreviewLightProbe {
    pub fn validate(&self) -> Result<(), PreviewLightingValidationError> {
        if self.id.trim().is_empty() {
            return Err(PreviewLightingValidationError::EmptyProbeId);
        }

        if !is_finite_point3(self.position) {
            return Err(PreviewLightingValidationError::InvalidProbePosition {
                id: self.id.clone(),
            });
        }

        if !is_unit_level(self.ambient_level)
            || !is_unit_level(self.direct_level)
            || !is_unit_level(self.total_level)
        {
            return Err(PreviewLightingValidationError::InvalidProbeLevel {
                id: self.id.clone(),
            });
        }

        Ok(())
    }
}

impl PreviewScene {
    pub fn validate(&self) -> Result<(), PreviewSceneValidationError> {
        if self.grid.columns == 0 || self.grid.rows == 0 {
            return Err(PreviewSceneValidationError::InvalidGridSize);
        }

        if !self.grid.world_width.is_finite()
            || !self.grid.world_height.is_finite()
            || self.grid.world_width <= 0.0
            || self.grid.world_height <= 0.0
        {
            return Err(PreviewSceneValidationError::InvalidWorldSize);
        }

        if self
            .sprite
            .size
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(PreviewSceneValidationError::InvalidSpriteSize);
        }

        if self
            .sprite
            .color
            .iter()
            .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
        {
            return Err(PreviewSceneValidationError::InvalidSpriteColor);
        }

        let path = self.sprite.path;
        if !path.horizontal_amplitude.is_finite()
            || !path.vertical_amplitude.is_finite()
            || !path.seconds_per_loop.is_finite()
            || path.horizontal_amplitude < 0.0
            || path.vertical_amplitude < 0.0
            || path.seconds_per_loop <= 0.0
        {
            return Err(PreviewSceneValidationError::InvalidMotionPath);
        }

        Ok(())
    }
}

impl PreviewSnapshot {
    pub fn validate(&self) -> Result<(), PreviewSnapshotValidationError> {
        if self.schema_version != PREVIEW_SNAPSHOT_SCHEMA_VERSION {
            return Err(PreviewSnapshotValidationError::UnsupportedSchemaVersion {
                actual: self.schema_version,
            });
        }

        self.scene
            .validate()
            .map_err(PreviewSnapshotValidationError::InvalidScene)?;
        self.camera
            .validate()
            .map_err(PreviewSnapshotValidationError::InvalidCamera)?;
        self.scene_batch
            .validate()
            .map_err(PreviewSnapshotValidationError::InvalidSceneBatch)?;
        self.editor_overlay_batch
            .validate()
            .map_err(PreviewSnapshotValidationError::InvalidEditorOverlayBatch)?;
        self.lighting
            .validate()
            .map_err(PreviewSnapshotValidationError::InvalidLighting)?;

        Ok(())
    }
}

impl SpriteBatch {
    pub fn validate(&self) -> Result<(), SpriteBatchValidationError> {
        if self.schema_version != SPRITE_BATCH_SCHEMA_VERSION {
            return Err(SpriteBatchValidationError::UnsupportedSchemaVersion {
                actual: self.schema_version,
            });
        }

        if self.id.trim().is_empty() {
            return Err(SpriteBatchValidationError::EmptyBatchId);
        }

        for instance in &self.instances {
            instance.validate()?;
        }

        Ok(())
    }

    pub fn sorted_instances(&self) -> Vec<&SpriteInstance> {
        let mut instances = self.instances.iter().collect::<Vec<_>>();
        instances.sort_by(|a, b| {
            a.layer
                .cmp(&b.layer)
                .then_with(|| a.depth.total_cmp(&b.depth))
                .then_with(|| a.id.cmp(&b.id))
        });
        instances
    }

    pub fn atlas_groups_in_draw_order(&self) -> Vec<SpriteAtlasBatchGroup> {
        let mut groups = Vec::new();

        for instance in self.sorted_instances() {
            if groups.last().is_some_and(|group: &SpriteAtlasBatchGroup| {
                group.atlas_id == instance.source.atlas_id
            }) {
                groups
                    .last_mut()
                    .expect("last group exists")
                    .instances
                    .push(instance.clone());
                continue;
            }

            groups.push(SpriteAtlasBatchGroup {
                atlas_id: instance.source.atlas_id.clone(),
                instances: vec![instance.clone()],
            });
        }

        groups
    }
}

impl SpriteInstance {
    pub fn validate(&self) -> Result<(), SpriteBatchValidationError> {
        if self.id.trim().is_empty() {
            return Err(SpriteBatchValidationError::EmptyInstanceId);
        }

        if self.source.atlas_id.trim().is_empty() {
            return Err(SpriteBatchValidationError::EmptyAtlasId {
                instance_id: self.id.clone(),
            });
        }

        if self.source.sprite_id.trim().is_empty() {
            return Err(SpriteBatchValidationError::EmptySpriteId {
                instance_id: self.id.clone(),
            });
        }

        if self
            .source
            .source_rect
            .is_some_and(|rect| rect.width == 0 || rect.height == 0)
        {
            return Err(SpriteBatchValidationError::InvalidSourceRect {
                instance_id: self.id.clone(),
            });
        }

        if self.position.iter().any(|value| !value.is_finite()) {
            return Err(SpriteBatchValidationError::InvalidPosition {
                instance_id: self.id.clone(),
            });
        }

        if self
            .size
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(SpriteBatchValidationError::InvalidSize {
                instance_id: self.id.clone(),
            });
        }

        if !self.depth.is_finite() {
            return Err(SpriteBatchValidationError::InvalidDepth {
                instance_id: self.id.clone(),
            });
        }

        if !self.rotation_radians.is_finite() {
            return Err(SpriteBatchValidationError::InvalidRotation {
                instance_id: self.id.clone(),
            });
        }

        if self
            .tint
            .iter()
            .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
        {
            return Err(SpriteBatchValidationError::InvalidTint {
                instance_id: self.id.clone(),
            });
        }

        Ok(())
    }
}

impl OverlayMeshBatch {
    pub fn validate(&self) -> Result<(), OverlayMeshValidationError> {
        if self.id.trim().is_empty() {
            return Err(OverlayMeshValidationError::EmptyBatchId);
        }

        if self.indices.len() % 3 != 0 {
            return Err(OverlayMeshValidationError::InvalidIndexCount {
                index_count: self.indices.len(),
            });
        }

        let mut source_ids = std::collections::HashSet::new();
        for source in &self.source_primitives {
            source.validate()?;
            if !source_ids.insert(source.id.as_str()) {
                return Err(OverlayMeshValidationError::DuplicateSourcePrimitiveId {
                    id: source.id.clone(),
                });
            }
        }

        for (vertex_index, vertex) in self.vertices.iter().enumerate() {
            vertex.validate(vertex_index, &source_ids)?;
        }

        let vertex_count = self.vertices.len();
        for (index_position, index_value) in self.indices.iter().copied().enumerate() {
            if index_value as usize >= vertex_count {
                return Err(OverlayMeshValidationError::InvalidIndex {
                    index_position,
                    index_value,
                    vertex_count,
                });
            }
        }

        Ok(())
    }
}

impl OverlayMeshVertex {
    fn validate(
        &self,
        vertex_index: usize,
        source_ids: &std::collections::HashSet<&str>,
    ) -> Result<(), OverlayMeshValidationError> {
        if self.position.iter().any(|value| !value.is_finite()) {
            return Err(OverlayMeshValidationError::InvalidVertexPosition { vertex_index });
        }

        if self
            .color
            .iter()
            .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
        {
            return Err(OverlayMeshValidationError::InvalidVertexColor { vertex_index });
        }

        if !self.depth.is_finite() {
            return Err(OverlayMeshValidationError::InvalidVertexDepth { vertex_index });
        }

        if self.source_primitive_id.trim().is_empty() {
            return Err(OverlayMeshValidationError::EmptyVertexSourcePrimitiveId { vertex_index });
        }

        if !source_ids.contains(self.source_primitive_id.as_str()) {
            return Err(OverlayMeshValidationError::UnknownVertexSourcePrimitiveId {
                vertex_index,
                source_primitive_id: self.source_primitive_id.clone(),
            });
        }

        if self
            .antialias_fringe
            .is_some_and(|fringe| !fringe.is_valid())
        {
            return Err(OverlayMeshValidationError::InvalidAntialiasFringe { vertex_index });
        }

        Ok(())
    }
}

impl OverlayMeshAntialiasFringe {
    fn is_valid(self) -> bool {
        self.distance.is_finite()
            && self.distance >= 0.0
            && self.coverage.is_finite()
            && (0.0..=1.0).contains(&self.coverage)
    }
}

impl OverlayMeshSourcePrimitive {
    fn validate(&self) -> Result<(), OverlayMeshValidationError> {
        if self.id.trim().is_empty() {
            return Err(OverlayMeshValidationError::EmptySourcePrimitiveId);
        }

        if !self.depth.is_finite() {
            return Err(OverlayMeshValidationError::InvalidSourcePrimitiveDepth {
                id: self.id.clone(),
            });
        }

        if !self.bounds.is_valid() {
            return Err(OverlayMeshValidationError::InvalidSourcePrimitiveBounds {
                id: self.id.clone(),
            });
        }

        Ok(())
    }
}

impl OverlayMeshBounds {
    fn is_valid(self) -> bool {
        self.min
            .iter()
            .chain(self.max.iter())
            .all(|value| value.is_finite())
            && self.min[0] <= self.max[0]
            && self.min[1] <= self.max[1]
    }
}

pub fn tessellate_overlay_polyline_stroke(
    request: &OverlayStrokeTessellationRequest,
) -> Result<OverlayMeshBatch, OverlayTessellationError> {
    request.validate()?;

    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let half_width = request.stroke_width * 0.5;
    let last_segment_index = request.points.len() - 2;

    for segment_index in 0..=last_segment_index {
        let start = request.points[segment_index];
        let end = request.points[segment_index + 1];
        let basis = segment_basis(start, end, segment_index)?;
        let mut quad_start = start;
        let mut quad_end = end;

        if request.cap == OverlayStrokeCap::Square && segment_index == 0 {
            quad_start = sub2(quad_start, mul2(basis.direction, half_width));
        }

        if request.cap == OverlayStrokeCap::Square && segment_index == last_segment_index {
            quad_end = add2(quad_end, mul2(basis.direction, half_width));
        }

        add_stroke_segment_quad(
            &mut vertices,
            &mut indices,
            quad_start,
            quad_end,
            mul2(basis.normal, half_width),
            request,
        );
    }

    if request.cap == OverlayStrokeCap::Round {
        add_disc_mesh(
            &mut vertices,
            &mut indices,
            request.points[0],
            half_width,
            8,
            request,
        );
        add_disc_mesh(
            &mut vertices,
            &mut indices,
            *request
                .points
                .last()
                .expect("validated stroke has at least two points"),
            half_width,
            8,
            request,
        );
    }

    for point in request
        .points
        .iter()
        .copied()
        .skip(1)
        .take(request.points.len() - 2)
    {
        add_join_mesh(
            &mut vertices,
            &mut indices,
            point,
            half_width,
            request.join,
            request,
        );
    }

    if let Some(arrowhead) = request.arrowheads.start {
        let basis = segment_basis(request.points[0], request.points[1], 0)?;
        add_arrowhead_mesh(
            &mut vertices,
            &mut indices,
            request.points[0],
            basis.direction,
            basis.normal,
            arrowhead,
            true,
            request,
        );
    }

    if let Some(arrowhead) = request.arrowheads.end {
        let basis = segment_basis(
            request.points[last_segment_index],
            request.points[last_segment_index + 1],
            last_segment_index,
        )?;
        add_arrowhead_mesh(
            &mut vertices,
            &mut indices,
            request.points[last_segment_index + 1],
            basis.direction,
            basis.normal,
            arrowhead,
            false,
            request,
        );
    }

    overlay_mesh_from_parts(
        request.batch_id.clone(),
        request.primitive_id.clone(),
        vertices,
        indices,
        request.layer,
        request.depth,
        request.source_order,
    )
}

pub fn tessellate_overlay_convex_polygon_fill(
    request: &OverlayFillTessellationRequest,
) -> Result<OverlayMeshBatch, OverlayTessellationError> {
    request.validate()?;

    if polygon_signed_area(&request.points).abs() <= f32::EPSILON {
        return Err(OverlayTessellationError::DegeneratePolygon);
    }

    let mut vertices = Vec::with_capacity(request.points.len());
    let mut indices = Vec::with_capacity((request.points.len() - 2) * 3);

    for point in &request.points {
        vertices.push(OverlayMeshVertex {
            position: *point,
            color: request.color,
            layer: request.layer,
            depth: request.depth,
            source_order: request.source_order,
            source_primitive_id: request.primitive_id.clone(),
            antialias_fringe: None,
        });
    }

    for index in 1..request.points.len() - 1 {
        indices.extend_from_slice(&[0, index as u32, (index + 1) as u32]);
    }

    overlay_mesh_from_parts(
        request.batch_id.clone(),
        request.primitive_id.clone(),
        vertices,
        indices,
        request.layer,
        request.depth,
        request.source_order,
    )
}

impl OverlayStrokeTessellationRequest {
    fn validate(&self) -> Result<(), OverlayTessellationError> {
        validate_tessellation_ids(&self.batch_id, &self.primitive_id)?;
        validate_tessellation_points(&self.points, 2)?;
        validate_tessellation_color(self.color)?;

        if !self.stroke_width.is_finite() || self.stroke_width <= 0.0 {
            return Err(OverlayTessellationError::InvalidStrokeWidth);
        }

        if !self.depth.is_finite() {
            return Err(OverlayTessellationError::InvalidDepth);
        }

        if !self.miter_limit.is_finite() || self.miter_limit < 1.0 {
            return Err(OverlayTessellationError::InvalidMiterLimit);
        }

        if !self.flattening_tolerance.is_finite() || self.flattening_tolerance <= 0.0 {
            return Err(OverlayTessellationError::InvalidFlatteningTolerance);
        }

        validate_arrowhead(self.arrowheads.start, OverlayArrowheadEndpoint::Start)?;
        validate_arrowhead(self.arrowheads.end, OverlayArrowheadEndpoint::End)?;

        for segment_index in 0..self.points.len() - 1 {
            segment_basis(
                self.points[segment_index],
                self.points[segment_index + 1],
                segment_index,
            )?;
        }

        Ok(())
    }
}

impl OverlayFillTessellationRequest {
    fn validate(&self) -> Result<(), OverlayTessellationError> {
        validate_tessellation_ids(&self.batch_id, &self.primitive_id)?;
        validate_tessellation_points(&self.points, 3)?;
        validate_tessellation_color(self.color)?;

        if !self.depth.is_finite() {
            return Err(OverlayTessellationError::InvalidDepth);
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct OverlaySegmentBasis {
    direction: [f32; 2],
    normal: [f32; 2],
}

fn segment_basis(
    start: [f32; 2],
    end: [f32; 2],
    segment_index: usize,
) -> Result<OverlaySegmentBasis, OverlayTessellationError> {
    let delta = sub2(end, start);
    let length = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();

    if !length.is_finite() || length <= f32::EPSILON {
        return Err(OverlayTessellationError::DegenerateSegment { segment_index });
    }

    let direction = [delta[0] / length, delta[1] / length];

    Ok(OverlaySegmentBasis {
        direction,
        normal: [-direction[1], direction[0]],
    })
}

fn add_stroke_segment_quad(
    vertices: &mut Vec<OverlayMeshVertex>,
    indices: &mut Vec<u32>,
    start: [f32; 2],
    end: [f32; 2],
    normal: [f32; 2],
    request: &OverlayStrokeTessellationRequest,
) {
    let base = vertices.len() as u32;
    for position in [
        add2(start, normal),
        add2(end, normal),
        sub2(end, normal),
        sub2(start, normal),
    ] {
        vertices.push(stroke_vertex(position, request, None));
    }

    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn add_join_mesh(
    vertices: &mut Vec<OverlayMeshVertex>,
    indices: &mut Vec<u32>,
    center: [f32; 2],
    radius: f32,
    join: OverlayStrokeJoin,
    request: &OverlayStrokeTessellationRequest,
) {
    match join {
        OverlayStrokeJoin::Bevel => {
            add_fan_mesh(
                vertices,
                indices,
                center,
                &[
                    [center[0], center[1] + radius],
                    [center[0] + radius, center[1]],
                    [center[0], center[1] - radius],
                    [center[0] - radius, center[1]],
                ],
                request,
            );
        }
        OverlayStrokeJoin::Miter => {
            let radius = radius * request.miter_limit.min(2.0);
            add_fan_mesh(
                vertices,
                indices,
                center,
                &[
                    [center[0] - radius, center[1] - radius],
                    [center[0] + radius, center[1] - radius],
                    [center[0] + radius, center[1] + radius],
                    [center[0] - radius, center[1] + radius],
                ],
                request,
            );
        }
        OverlayStrokeJoin::Round => {
            add_disc_mesh(vertices, indices, center, radius, 8, request);
        }
    }
}

fn add_disc_mesh(
    vertices: &mut Vec<OverlayMeshVertex>,
    indices: &mut Vec<u32>,
    center: [f32; 2],
    radius: f32,
    segments: usize,
    request: &OverlayStrokeTessellationRequest,
) {
    let mut ring = Vec::with_capacity(segments);
    for index in 0..segments {
        let radians = std::f32::consts::TAU * index as f32 / segments as f32;
        ring.push([
            center[0] + radians.cos() * radius,
            center[1] + radians.sin() * radius,
        ]);
    }
    add_fan_mesh(vertices, indices, center, &ring, request);
}

fn add_fan_mesh(
    vertices: &mut Vec<OverlayMeshVertex>,
    indices: &mut Vec<u32>,
    center: [f32; 2],
    ring: &[[f32; 2]],
    request: &OverlayStrokeTessellationRequest,
) {
    let center_index = vertices.len() as u32;
    vertices.push(stroke_vertex(center, request, None));

    for point in ring {
        vertices.push(stroke_vertex(*point, request, None));
    }

    for index in 0..ring.len() {
        let current = center_index + 1 + index as u32;
        let next = center_index + 1 + ((index + 1) % ring.len()) as u32;
        indices.extend_from_slice(&[center_index, current, next]);
    }
}

fn add_arrowhead_mesh(
    vertices: &mut Vec<OverlayMeshVertex>,
    indices: &mut Vec<u32>,
    tip: [f32; 2],
    direction: [f32; 2],
    normal: [f32; 2],
    arrowhead: OverlayArrowhead,
    is_start: bool,
    request: &OverlayStrokeTessellationRequest,
) {
    let base_direction = if is_start {
        direction
    } else {
        [-direction[0], -direction[1]]
    };
    let base_center = add2(tip, mul2(base_direction, arrowhead.length));
    let half_width = arrowhead.width * 0.5;
    let base = vertices.len() as u32;

    for position in [
        tip,
        add2(base_center, mul2(normal, half_width)),
        sub2(base_center, mul2(normal, half_width)),
    ] {
        vertices.push(stroke_vertex(position, request, None));
    }

    indices.extend_from_slice(&[base, base + 1, base + 2]);
}

fn stroke_vertex(
    position: [f32; 2],
    request: &OverlayStrokeTessellationRequest,
    antialias_fringe: Option<OverlayMeshAntialiasFringe>,
) -> OverlayMeshVertex {
    OverlayMeshVertex {
        position,
        color: request.color,
        layer: request.layer,
        depth: request.depth,
        source_order: request.source_order,
        source_primitive_id: request.primitive_id.clone(),
        antialias_fringe,
    }
}

fn overlay_mesh_from_parts(
    batch_id: String,
    primitive_id: String,
    vertices: Vec<OverlayMeshVertex>,
    indices: Vec<u32>,
    layer: i32,
    depth: f32,
    source_order: u32,
) -> Result<OverlayMeshBatch, OverlayTessellationError> {
    let bounds = mesh_bounds_from_vertices(&vertices).unwrap_or(OverlayMeshBounds {
        min: [0.0, 0.0],
        max: [0.0, 0.0],
    });
    let batch = OverlayMeshBatch {
        id: batch_id,
        vertices,
        indices,
        source_primitives: vec![OverlayMeshSourcePrimitive {
            id: primitive_id,
            bounds,
            layer,
            depth,
            source_order,
        }],
    };

    batch
        .validate()
        .map_err(OverlayTessellationError::InvalidMesh)?;

    Ok(batch)
}

fn mesh_bounds_from_vertices(vertices: &[OverlayMeshVertex]) -> Option<OverlayMeshBounds> {
    let first = vertices.first()?;
    let mut min = first.position;
    let mut max = first.position;

    for vertex in vertices.iter().skip(1) {
        min[0] = min[0].min(vertex.position[0]);
        min[1] = min[1].min(vertex.position[1]);
        max[0] = max[0].max(vertex.position[0]);
        max[1] = max[1].max(vertex.position[1]);
    }

    Some(OverlayMeshBounds { min, max })
}

fn validate_tessellation_ids(
    batch_id: &str,
    primitive_id: &str,
) -> Result<(), OverlayTessellationError> {
    if batch_id.trim().is_empty() {
        return Err(OverlayTessellationError::EmptyBatchId);
    }

    if primitive_id.trim().is_empty() {
        return Err(OverlayTessellationError::EmptyPrimitiveId);
    }

    Ok(())
}

fn validate_tessellation_points(
    points: &[[f32; 2]],
    minimum: usize,
) -> Result<(), OverlayTessellationError> {
    if points.len() < minimum {
        return Err(OverlayTessellationError::NotEnoughPoints {
            actual: points.len(),
            minimum,
        });
    }

    for (point_index, point) in points.iter().enumerate() {
        if point.iter().any(|value| !value.is_finite()) {
            return Err(OverlayTessellationError::InvalidPoint { point_index });
        }
    }

    Ok(())
}

fn validate_tessellation_color(color: [f32; 4]) -> Result<(), OverlayTessellationError> {
    if color
        .iter()
        .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
    {
        return Err(OverlayTessellationError::InvalidColor);
    }

    Ok(())
}

fn validate_arrowhead(
    arrowhead: Option<OverlayArrowhead>,
    endpoint: OverlayArrowheadEndpoint,
) -> Result<(), OverlayTessellationError> {
    if arrowhead.is_some_and(|arrowhead| {
        !arrowhead.length.is_finite()
            || arrowhead.length <= 0.0
            || !arrowhead.width.is_finite()
            || arrowhead.width <= 0.0
    }) {
        return Err(OverlayTessellationError::InvalidArrowhead { endpoint });
    }

    Ok(())
}

fn polygon_signed_area(points: &[[f32; 2]]) -> f32 {
    let mut area = 0.0;

    for index in 0..points.len() {
        let current = points[index];
        let next = points[(index + 1) % points.len()];
        area += current[0] * next[1] - next[0] * current[1];
    }

    area * 0.5
}

fn add2(left: [f32; 2], right: [f32; 2]) -> [f32; 2] {
    [left[0] + right[0], left[1] + right[1]]
}

fn sub2(left: [f32; 2], right: [f32; 2]) -> [f32; 2] {
    [left[0] - right[0], left[1] - right[1]]
}

fn mul2(value: [f32; 2], scale: f32) -> [f32; 2] {
    [value[0] * scale, value[1] * scale]
}

impl OverlayPrimitiveBatch {
    pub fn validate(&self) -> Result<(), OverlayPrimitiveValidationError> {
        if self.id.trim().is_empty() {
            return Err(OverlayPrimitiveValidationError::EmptyBatchId);
        }

        for primitive in &self.primitives {
            primitive.validate()?;
        }

        Ok(())
    }

    pub fn to_sprite_batch(&self) -> Result<SpriteBatch, OverlayPrimitiveValidationError> {
        self.validate()?;

        let mut instances = Vec::new();
        for primitive in &self.primitives {
            primitive.add_sprite_instances(&mut instances)?;
        }

        Ok(SpriteBatch {
            schema_version: SPRITE_BATCH_SCHEMA_VERSION,
            id: self.id.clone(),
            instances,
        })
    }
}

impl OverlayPrimitive {
    pub fn validate(&self) -> Result<(), OverlayPrimitiveValidationError> {
        if self.id.trim().is_empty() {
            return Err(OverlayPrimitiveValidationError::EmptyPrimitiveId);
        }

        if self
            .style
            .color
            .iter()
            .any(|channel| !channel.is_finite() || !(0.0..=1.0).contains(channel))
        {
            return Err(OverlayPrimitiveValidationError::InvalidStyleColor {
                id: self.id.clone(),
            });
        }

        if !self.style.depth.is_finite() {
            return Err(OverlayPrimitiveValidationError::InvalidStyleDepth {
                id: self.id.clone(),
            });
        }

        self.shape.validate(&self.id)
    }

    fn add_sprite_instances(
        &self,
        instances: &mut Vec<SpriteInstance>,
    ) -> Result<(), OverlayPrimitiveValidationError> {
        match self.shape {
            OverlayPrimitiveShape::FilledQuad { center, size } => {
                instances.push(overlay_sprite_instance(
                    self.id.clone(),
                    center,
                    size,
                    self.style,
                    0.0,
                ));
            }
            OverlayPrimitiveShape::Line {
                start,
                end,
                thickness,
            } => {
                let (position, size, rotation_radians) =
                    line_rect(&self.id, start, end, thickness)?;
                let mut instance =
                    overlay_sprite_instance(self.id.clone(), position, size, self.style, 0.0);
                instance.rotation_radians = rotation_radians;
                instances.push(instance);
            }
            OverlayPrimitiveShape::RectOutline {
                center,
                size,
                thickness,
            } => {
                let half_width = size[0] * 0.5;
                let half_height = size[1] * 0.5;
                for (suffix, position, edge_size, depth_offset) in [
                    (
                        "top",
                        [center[0], center[1] + half_height],
                        [size[0] + thickness * 2.0, thickness],
                        0.0,
                    ),
                    (
                        "bottom",
                        [center[0], center[1] - half_height],
                        [size[0] + thickness * 2.0, thickness],
                        0.0001,
                    ),
                    (
                        "left",
                        [center[0] - half_width, center[1]],
                        [thickness, size[1] + thickness * 2.0],
                        0.0002,
                    ),
                    (
                        "right",
                        [center[0] + half_width, center[1]],
                        [thickness, size[1] + thickness * 2.0],
                        0.0003,
                    ),
                ] {
                    instances.push(overlay_sprite_instance(
                        format!("{}.{}", self.id, suffix),
                        position,
                        edge_size,
                        self.style,
                        depth_offset,
                    ));
                }
            }
            OverlayPrimitiveShape::Crosshair {
                center,
                size,
                thickness,
            } => {
                for (suffix, edge_size, depth_offset) in [
                    ("horizontal", [size, thickness], 0.0),
                    ("vertical", [thickness, size], 0.0001),
                ] {
                    instances.push(overlay_sprite_instance(
                        format!("{}.{}", self.id, suffix),
                        center,
                        edge_size,
                        self.style,
                        depth_offset,
                    ));
                }
            }
        }

        Ok(())
    }
}

impl OverlayPrimitiveShape {
    fn validate(&self, id: &str) -> Result<(), OverlayPrimitiveValidationError> {
        match self {
            Self::FilledQuad { center, size } => {
                validate_point(id, *center)?;
                validate_size(id, *size)?;
            }
            Self::Line {
                start,
                end,
                thickness,
            } => {
                validate_point(id, *start)?;
                validate_point(id, *end)?;
                validate_thickness(id, *thickness)?;
                line_rect(id, *start, *end, *thickness)?;
            }
            Self::RectOutline {
                center,
                size,
                thickness,
            } => {
                validate_point(id, *center)?;
                validate_size(id, *size)?;
                validate_thickness(id, *thickness)?;
            }
            Self::Crosshair {
                center,
                size,
                thickness,
            } => {
                validate_point(id, *center)?;
                if !size.is_finite() || *size <= 0.0 {
                    return Err(OverlayPrimitiveValidationError::InvalidSize {
                        id: id.to_string(),
                    });
                }
                validate_thickness(id, *thickness)?;
            }
        }

        Ok(())
    }
}

impl OverlayTextLayoutContext {
    pub fn validate(&self) -> Result<(), OverlayTextValidationError> {
        self.camera
            .validate()
            .map_err(OverlayTextValidationError::InvalidLayoutCamera)?;

        if self
            .surface_size
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(OverlayTextValidationError::InvalidLayoutSurface);
        }

        Ok(())
    }
}

impl OverlayTextLabelBatch {
    pub fn validate(&self) -> Result<(), OverlayTextValidationError> {
        if self.id.trim().is_empty() {
            return Err(OverlayTextValidationError::EmptyBatchId);
        }

        for label in &self.labels {
            label.validate()?;
        }

        Ok(())
    }

    pub fn to_sprite_batch(
        &self,
        context: OverlayTextLayoutContext,
    ) -> Result<SpriteBatch, OverlayTextValidationError> {
        self.validate()?;
        context.validate()?;

        let mut instances = Vec::new();
        for label in &self.labels {
            label.add_sprite_instances(&mut instances, context)?;
        }

        Ok(SpriteBatch {
            schema_version: SPRITE_BATCH_SCHEMA_VERSION,
            id: self.id.clone(),
            instances,
        })
    }

    pub fn to_sdf_text_batch(
        &self,
        context: OverlayTextLayoutContext,
    ) -> Result<OverlaySdfTextBatch, OverlayTextValidationError> {
        self.validate()?;
        context.validate()?;

        let mut glyphs = Vec::new();
        for label in &self.labels {
            label.add_sdf_glyph_instances(&mut glyphs, context)?;
        }

        Ok(OverlaySdfTextBatch {
            id: self.id.clone(),
            atlas_id: PREVIEW_SDF_TEXT_ATLAS_ID.to_string(),
            glyphs,
        })
    }
}

impl OverlayTextLabel {
    pub fn validate(&self) -> Result<(), OverlayTextValidationError> {
        if self.id.trim().is_empty() {
            return Err(OverlayTextValidationError::EmptyLabelId);
        }

        if self.text.is_empty() {
            return Err(OverlayTextValidationError::EmptyText {
                id: self.id.clone(),
            });
        }

        let character_count = self.text.chars().count();
        if character_count > PREVIEW_TEXT_MAX_CHARS {
            return Err(OverlayTextValidationError::TextTooLong {
                id: self.id.clone(),
                actual: character_count,
            });
        }

        for character in self.text.chars() {
            if canonical_text_character(character).is_none() {
                return Err(OverlayTextValidationError::UnsupportedCharacter {
                    id: self.id.clone(),
                    character,
                });
            }
        }

        if !self.anchor.position().iter().all(|value| value.is_finite()) {
            return Err(OverlayTextValidationError::InvalidAnchor {
                id: self.id.clone(),
            });
        }

        if self
            .color
            .iter()
            .any(|channel| !channel.is_finite() || !(0.0..=1.0).contains(channel))
        {
            return Err(OverlayTextValidationError::InvalidColor {
                id: self.id.clone(),
            });
        }

        if !self.depth.is_finite() {
            return Err(OverlayTextValidationError::InvalidDepth {
                id: self.id.clone(),
            });
        }

        if !self.scale.glyph_height().is_finite() || self.scale.glyph_height() <= 0.0 {
            return Err(OverlayTextValidationError::InvalidScale {
                id: self.id.clone(),
            });
        }

        Ok(())
    }

    fn add_sprite_instances(
        &self,
        instances: &mut Vec<SpriteInstance>,
        context: OverlayTextLayoutContext,
    ) -> Result<(), OverlayTextValidationError> {
        let glyph_height = self.glyph_height_world(context);
        let glyph_width =
            glyph_height * PREVIEW_TEXT_GLYPH_WIDTH as f32 / PREVIEW_TEXT_GLYPH_HEIGHT as f32;
        let advance = glyph_width + glyph_height * 0.18;
        let anchor = self.anchor.world_position(context);
        let mut cursor_x = anchor[0];

        for (index, character) in self.text.chars().enumerate() {
            let canonical = canonical_text_character(character).ok_or_else(|| {
                OverlayTextValidationError::UnsupportedCharacter {
                    id: self.id.clone(),
                    character,
                }
            })?;

            if canonical != ' ' {
                instances.push(SpriteInstance {
                    id: format!("{}.glyph.{index}", self.id),
                    source: text_glyph_source_ref(canonical),
                    position: [cursor_x + glyph_width * 0.5, anchor[1]],
                    size: [glyph_width, glyph_height],
                    layer: self.layer,
                    depth: self.depth + index as f32 * 0.00001,
                    tint: self.color,
                    flip_x: false,
                    flip_y: false,
                    rotation_radians: 0.0,
                });
            }

            cursor_x += advance;
        }

        Ok(())
    }

    fn add_sdf_glyph_instances(
        &self,
        glyphs: &mut Vec<OverlaySdfGlyphInstance>,
        context: OverlayTextLayoutContext,
    ) -> Result<(), OverlayTextValidationError> {
        let glyph_height = self.glyph_height_world(context);
        let glyph_width =
            glyph_height * PREVIEW_TEXT_GLYPH_WIDTH as f32 / PREVIEW_TEXT_GLYPH_HEIGHT as f32;
        let advance = glyph_width + glyph_height * 0.18;
        let spread_world =
            glyph_height * PREVIEW_SDF_TEXT_SPREAD_PIXELS / PREVIEW_SDF_TEXT_GLYPH_SIZE as f32;
        let anchor = self.anchor.world_position(context);
        let mut cursor_x = anchor[0];

        for (index, character) in self.text.chars().enumerate() {
            let canonical = canonical_text_character(character).ok_or_else(|| {
                OverlayTextValidationError::UnsupportedCharacter {
                    id: self.id.clone(),
                    character,
                }
            })?;

            if canonical != ' ' {
                let glyph = preview_sdf_font_glyphs()
                    .into_iter()
                    .find(|glyph| glyph.character == canonical)
                    .expect("validated SDF glyph should exist");
                glyphs.push(OverlaySdfGlyphInstance {
                    id: format!("{}.sdf-glyph.{index}", self.id),
                    character: canonical,
                    source: SpriteSourceRef {
                        atlas_id: PREVIEW_SDF_TEXT_ATLAS_ID.to_string(),
                        sprite_id: glyph.sprite_id,
                        source_rect: Some(glyph.source_rect),
                    },
                    position: [cursor_x + glyph_width * 0.5, anchor[1]],
                    size: [glyph_width, glyph_height],
                    layer: self.layer,
                    depth: self.depth + index as f32 * 0.00001,
                    color: self.color,
                    spread_world,
                });
            }

            cursor_x += advance;
        }

        Ok(())
    }

    fn glyph_height_world(&self, context: OverlayTextLayoutContext) -> f32 {
        match self.scale {
            OverlayTextScale::World { glyph_height } => glyph_height,
            OverlayTextScale::Screen {
                glyph_height_pixels,
            } => context
                .camera
                .screen_delta_to_world_delta([0.0, glyph_height_pixels], context.surface_size)[1]
                .abs(),
        }
    }
}

impl OverlayTextAnchor {
    fn position(&self) -> [f32; 2] {
        match self {
            Self::World { position } | Self::Screen { position } => *position,
        }
    }

    fn world_position(&self, context: OverlayTextLayoutContext) -> [f32; 2] {
        match self {
            Self::World { position } => *position,
            Self::Screen { position } => context
                .camera
                .screen_to_world(*position, context.surface_size),
        }
    }
}

impl OverlayTextScale {
    fn glyph_height(&self) -> f32 {
        match self {
            Self::World { glyph_height } => *glyph_height,
            Self::Screen {
                glyph_height_pixels,
            } => *glyph_height_pixels,
        }
    }
}

impl MoveGizmo {
    pub fn validate(&self) -> Result<(), MoveGizmoValidationError> {
        if self.id.trim().is_empty() {
            return Err(MoveGizmoValidationError::EmptyGizmoId);
        }

        if self.selection_id.trim().is_empty() {
            return Err(MoveGizmoValidationError::EmptySelectionId);
        }

        if self.position.iter().any(|value| !value.is_finite()) {
            return Err(MoveGizmoValidationError::InvalidPosition);
        }

        if !self.axis_length.is_finite() || self.axis_length <= 0.0 {
            return Err(MoveGizmoValidationError::InvalidAxisLength);
        }

        if !self.handle_size.is_finite() || self.handle_size <= 0.0 {
            return Err(MoveGizmoValidationError::InvalidHandleSize);
        }

        Ok(())
    }

    pub fn overlay_primitives(&self) -> Result<OverlayPrimitiveBatch, MoveGizmoValidationError> {
        self.validate()?;

        let x_end = [self.position[0] + self.axis_length, self.position[1]];
        let y_end = [self.position[0], self.position[1] + self.axis_length];

        Ok(OverlayPrimitiveBatch {
            id: format!("{}.overlay", self.id),
            primitives: vec![
                OverlayPrimitive {
                    id: format!("{}.axis.x", self.id),
                    shape: OverlayPrimitiveShape::Line {
                        start: self.position,
                        end: x_end,
                        thickness: self.handle_size * 0.22,
                    },
                    style: OverlayStyle {
                        color: [1.0, 0.25, 0.18, 0.94],
                        layer: 1_020,
                        depth: 0.0,
                    },
                },
                OverlayPrimitive {
                    id: format!("{}.axis.y", self.id),
                    shape: OverlayPrimitiveShape::Line {
                        start: self.position,
                        end: y_end,
                        thickness: self.handle_size * 0.22,
                    },
                    style: OverlayStyle {
                        color: [0.18, 0.82, 0.42, 0.94],
                        layer: 1_020,
                        depth: 0.1,
                    },
                },
                OverlayPrimitive {
                    id: format!("{}.handle.x", self.id),
                    shape: OverlayPrimitiveShape::FilledQuad {
                        center: x_end,
                        size: [self.handle_size, self.handle_size],
                    },
                    style: OverlayStyle {
                        color: [1.0, 0.25, 0.18, 0.94],
                        layer: 1_021,
                        depth: 0.0,
                    },
                },
                OverlayPrimitive {
                    id: format!("{}.handle.y", self.id),
                    shape: OverlayPrimitiveShape::FilledQuad {
                        center: y_end,
                        size: [self.handle_size, self.handle_size],
                    },
                    style: OverlayStyle {
                        color: [0.18, 0.82, 0.42, 0.94],
                        layer: 1_021,
                        depth: 0.1,
                    },
                },
                OverlayPrimitive {
                    id: format!("{}.center", self.id),
                    shape: OverlayPrimitiveShape::Crosshair {
                        center: self.position,
                        size: self.handle_size * 1.6,
                        thickness: self.handle_size * 0.24,
                    },
                    style: OverlayStyle {
                        color: [1.0, 1.0, 1.0, 0.72],
                        layer: 1_022,
                        depth: 0.0,
                    },
                },
            ],
        })
    }

    pub fn moved_position(
        &self,
        camera: &Camera2d,
        drag: MoveGizmoDrag,
    ) -> Result<[f32; 2], MoveGizmoValidationError> {
        self.validate()?;
        drag.validate()?;

        let mut delta = camera.screen_delta_to_world_delta(drag.screen_delta, drag.surface_size);
        match drag.axis {
            MoveGizmoAxis::Free => {}
            MoveGizmoAxis::X => delta[1] = 0.0,
            MoveGizmoAxis::Y => delta[0] = 0.0,
        }

        Ok([self.position[0] + delta[0], self.position[1] + delta[1]])
    }
}

impl MoveGizmoDrag {
    pub fn validate(&self) -> Result<(), MoveGizmoValidationError> {
        if self.screen_delta.iter().any(|value| !value.is_finite()) {
            return Err(MoveGizmoValidationError::InvalidScreenDelta);
        }

        if self
            .surface_size
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(MoveGizmoValidationError::InvalidSurfaceSize);
        }

        Ok(())
    }
}

impl RotateScaleGizmo {
    pub fn validate(&self) -> Result<(), RotateScaleGizmoValidationError> {
        if self.id.trim().is_empty() {
            return Err(RotateScaleGizmoValidationError::EmptyGizmoId);
        }

        if self.selection_id.trim().is_empty() {
            return Err(RotateScaleGizmoValidationError::EmptySelectionId);
        }

        if self.center.iter().any(|value| !value.is_finite()) {
            return Err(RotateScaleGizmoValidationError::InvalidCenter);
        }

        if self
            .size
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(RotateScaleGizmoValidationError::InvalidSize);
        }

        if !self.handle_size.is_finite() || self.handle_size <= 0.0 {
            return Err(RotateScaleGizmoValidationError::InvalidHandleSize);
        }

        if !self.rotation_handle_offset.is_finite() || self.rotation_handle_offset <= 0.0 {
            return Err(RotateScaleGizmoValidationError::InvalidRotationHandleOffset);
        }

        Ok(())
    }

    pub fn overlay_primitives(
        &self,
    ) -> Result<OverlayPrimitiveBatch, RotateScaleGizmoValidationError> {
        self.validate()?;

        let corners = self.corners();
        let rotate_anchor = [
            self.center[0],
            self.center[1] + self.size[1] * 0.5 + self.rotation_handle_offset,
        ];
        let top_center = [self.center[0], self.center[1] + self.size[1] * 0.5];

        Ok(OverlayPrimitiveBatch {
            id: format!("{}.overlay", self.id),
            primitives: vec![
                OverlayPrimitive {
                    id: format!("{}.scale.box", self.id),
                    shape: OverlayPrimitiveShape::RectOutline {
                        center: self.center,
                        size: self.size,
                        thickness: self.handle_size * 0.18,
                    },
                    style: transform_gizmo_style([0.98, 0.82, 0.22, 0.92], 1_030, 0.0),
                },
                scale_handle_primitive(self, ScaleGizmoHandle::NorthWest, corners[0]),
                scale_handle_primitive(self, ScaleGizmoHandle::NorthEast, corners[1]),
                scale_handle_primitive(self, ScaleGizmoHandle::SouthEast, corners[2]),
                scale_handle_primitive(self, ScaleGizmoHandle::SouthWest, corners[3]),
                OverlayPrimitive {
                    id: format!("{}.rotate.stem", self.id),
                    shape: OverlayPrimitiveShape::Line {
                        start: top_center,
                        end: rotate_anchor,
                        thickness: self.handle_size * 0.14,
                    },
                    style: transform_gizmo_style([0.42, 0.78, 1.0, 0.9], 1_031, 0.0),
                },
                OverlayPrimitive {
                    id: format!("{}.rotate.handle", self.id),
                    shape: OverlayPrimitiveShape::Crosshair {
                        center: rotate_anchor,
                        size: self.handle_size * 1.5,
                        thickness: self.handle_size * 0.18,
                    },
                    style: transform_gizmo_style([0.42, 0.78, 1.0, 0.94], 1_032, 0.0),
                },
            ],
        })
    }

    pub fn scaled_size(
        &self,
        camera: &Camera2d,
        drag: ScaleGizmoDrag,
    ) -> Result<[f32; 2], RotateScaleGizmoValidationError> {
        self.validate()?;
        drag.validate()?;
        camera
            .validate()
            .map_err(|_| RotateScaleGizmoValidationError::InvalidCamera)?;

        let delta = camera.screen_delta_to_world_delta(drag.screen_delta, drag.surface_size);
        let width_delta = match drag.handle {
            ScaleGizmoHandle::NorthEast | ScaleGizmoHandle::SouthEast => delta[0] * 2.0,
            ScaleGizmoHandle::NorthWest | ScaleGizmoHandle::SouthWest => -delta[0] * 2.0,
        };
        let height_delta = match drag.handle {
            ScaleGizmoHandle::NorthEast | ScaleGizmoHandle::NorthWest => delta[1] * 2.0,
            ScaleGizmoHandle::SouthEast | ScaleGizmoHandle::SouthWest => -delta[1] * 2.0,
        };

        Ok([
            (self.size[0] + width_delta).max(self.handle_size),
            (self.size[1] + height_delta).max(self.handle_size),
        ])
    }

    pub fn rotation_delta_radians(
        &self,
        camera: &Camera2d,
        drag: RotateGizmoDrag,
    ) -> Result<f32, RotateScaleGizmoValidationError> {
        self.validate()?;
        drag.validate()?;
        camera
            .validate()
            .map_err(|_| RotateScaleGizmoValidationError::InvalidCamera)?;

        let start_world = camera.screen_to_world(drag.start_screen, drag.surface_size);
        let current_world = camera.screen_to_world(drag.current_screen, drag.surface_size);
        let start_angle = (start_world[1] - self.center[1]).atan2(start_world[0] - self.center[0]);
        let current_angle =
            (current_world[1] - self.center[1]).atan2(current_world[0] - self.center[0]);

        Ok(normalize_radians(current_angle - start_angle))
    }

    fn corners(&self) -> [[f32; 2]; 4] {
        let half_width = self.size[0] * 0.5;
        let half_height = self.size[1] * 0.5;

        [
            [self.center[0] - half_width, self.center[1] + half_height],
            [self.center[0] + half_width, self.center[1] + half_height],
            [self.center[0] + half_width, self.center[1] - half_height],
            [self.center[0] - half_width, self.center[1] - half_height],
        ]
    }
}

impl ScaleGizmoDrag {
    pub fn validate(&self) -> Result<(), RotateScaleGizmoValidationError> {
        if self.screen_delta.iter().any(|value| !value.is_finite()) {
            return Err(RotateScaleGizmoValidationError::InvalidScreenDelta);
        }

        validate_transform_surface_size(self.surface_size)
    }
}

impl RotateGizmoDrag {
    pub fn validate(&self) -> Result<(), RotateScaleGizmoValidationError> {
        if self
            .start_screen
            .iter()
            .chain(self.current_screen.iter())
            .any(|value| !value.is_finite())
        {
            return Err(RotateScaleGizmoValidationError::InvalidPointer);
        }

        validate_transform_surface_size(self.surface_size)
    }
}

impl TransformGizmoSnapState {
    pub const fn disabled() -> Self {
        Self {
            enabled: false,
            grid_size: 1.0,
            angle_degrees: 15.0,
        }
    }

    pub const fn grid_and_angle(grid_size: f32, angle_degrees: f32) -> Self {
        Self {
            enabled: true,
            grid_size,
            angle_degrees,
        }
    }
}

impl TransformGizmoKeyboardModifiers {
    pub const fn none() -> Self {
        Self {
            snap: false,
            axis_lock: None,
        }
    }
}

impl TransformGizmoPointerInput {
    pub fn validate(&self) -> Result<(), TransformGizmoPointerError> {
        if self.pointer_screen.iter().any(|value| !value.is_finite()) {
            return Err(TransformGizmoPointerError::InvalidPointer);
        }

        if self
            .surface_size
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(TransformGizmoPointerError::InvalidSurfaceSize);
        }

        Ok(())
    }
}

impl TransformGizmoUxState {
    pub fn idle(selection_id: impl Into<String>) -> Self {
        Self {
            selection_id: selection_id.into(),
            hovered_handle: None,
            active_handle: None,
            snapping: TransformGizmoSnapState::disabled(),
            keyboard_modifiers: TransformGizmoKeyboardModifiers::none(),
            error_message: None,
        }
    }

    pub fn validate(&self) -> Result<(), TransformGizmoUxValidationError> {
        if self.selection_id.trim().is_empty() {
            return Err(TransformGizmoUxValidationError::EmptySelectionId);
        }

        let snap_requested = self.snapping.enabled || self.keyboard_modifiers.snap;

        if snap_requested
            && (!self.snapping.grid_size.is_finite() || self.snapping.grid_size <= 0.0)
        {
            return Err(TransformGizmoUxValidationError::InvalidSnapGridSize);
        }

        if snap_requested
            && (!self.snapping.angle_degrees.is_finite()
                || self.snapping.angle_degrees <= 0.0
                || self.snapping.angle_degrees > 360.0)
        {
            return Err(TransformGizmoUxValidationError::InvalidSnapAngle);
        }

        if self
            .error_message
            .as_ref()
            .is_some_and(|message| message.trim().is_empty())
        {
            return Err(TransformGizmoUxValidationError::EmptyErrorMessage);
        }

        Ok(())
    }

    pub fn handle_visual_state(
        &self,
        handle: TransformGizmoHandle,
    ) -> Result<TransformGizmoHandleVisualState, TransformGizmoUxValidationError> {
        self.validate()?;

        if self.error_message.is_some() {
            return Ok(TransformGizmoHandleVisualState::Disabled);
        }

        if self.active_handle == Some(handle) {
            return Ok(TransformGizmoHandleVisualState::Active);
        }

        if self.hovered_handle == Some(handle) {
            return Ok(TransformGizmoHandleVisualState::Hovered);
        }

        Ok(TransformGizmoHandleVisualState::Resting)
    }

    pub fn status_message(&self) -> Result<String, TransformGizmoUxValidationError> {
        self.validate()?;

        if let Some(message) = &self.error_message {
            return Ok(format!("Transform gizmo error: {message}"));
        }

        let interaction = if let Some(handle) = self.active_handle {
            format!("Dragging {}", handle.label())
        } else if let Some(handle) = self.hovered_handle {
            format!("Ready to drag {}", handle.label())
        } else {
            "Transform gizmo ready".to_string()
        };

        Ok(format!(
            "{interaction}. {} {}",
            self.snapping.status_fragment(self.keyboard_modifiers.snap),
            axis_lock_status_fragment(self.keyboard_modifiers.axis_lock)
        ))
    }

    pub fn apply_pointer_event(
        &self,
        move_gizmo: &MoveGizmo,
        rotate_scale_gizmo: &RotateScaleGizmo,
        camera: &Camera2d,
        input: TransformGizmoPointerInput,
    ) -> Result<TransformGizmoPointerUpdate, TransformGizmoPointerError> {
        self.validate()
            .map_err(TransformGizmoPointerError::InvalidUxState)?;
        move_gizmo
            .validate()
            .map_err(TransformGizmoPointerError::InvalidMoveGizmo)?;
        rotate_scale_gizmo
            .validate()
            .map_err(TransformGizmoPointerError::InvalidRotateScaleGizmo)?;
        camera
            .validate()
            .map_err(TransformGizmoPointerError::InvalidCamera)?;
        input.validate()?;

        let hit = hit_test_transform_gizmo(move_gizmo, rotate_scale_gizmo, camera, input);
        let mut state = self.clone();
        state.snapping = input.snapping;
        state.keyboard_modifiers = input.keyboard_modifiers;
        state.error_message = None;

        match input.phase {
            TransformGizmoPointerPhase::Hover => {
                if state.active_handle.is_none() {
                    state.hovered_handle = hit.handle;
                }
            }
            TransformGizmoPointerPhase::PointerDown => {
                state.hovered_handle = hit.handle;
                state.active_handle = hit.handle;
            }
            TransformGizmoPointerPhase::Drag => {
                state.hovered_handle = hit.handle;
            }
            TransformGizmoPointerPhase::PointerUp => {
                state.hovered_handle = hit.handle;
                state.active_handle = None;
            }
            TransformGizmoPointerPhase::Cancel => {
                state.hovered_handle = None;
                state.active_handle = None;
            }
        }

        state
            .validate()
            .map_err(TransformGizmoPointerError::InvalidUxState)?;

        let status_message = if input.phase == TransformGizmoPointerPhase::Cancel {
            format!(
                "Transform drag cancelled. {} {}",
                state
                    .snapping
                    .status_fragment(state.keyboard_modifiers.snap),
                axis_lock_status_fragment(state.keyboard_modifiers.axis_lock)
            )
        } else {
            state
                .status_message()
                .map_err(TransformGizmoPointerError::InvalidUxState)?
        };

        Ok(TransformGizmoPointerUpdate {
            state,
            hit,
            status_message,
        })
    }
}

impl TransformGizmoSnapState {
    fn status_fragment(&self, modifier_pressed: bool) -> String {
        if self.enabled || modifier_pressed {
            format!(
                "Snapping grid {:.2}, angle {:.1} deg.",
                self.grid_size, self.angle_degrees
            )
        } else {
            "Snapping off.".to_string()
        }
    }
}

impl TransformGizmoHandle {
    fn label(self) -> &'static str {
        match self {
            Self::MoveFree => "move center",
            Self::MoveX => "move X axis",
            Self::MoveY => "move Y axis",
            Self::Rotate => "rotation handle",
            Self::ScaleNorthWest => "north-west scale handle",
            Self::ScaleNorthEast => "north-east scale handle",
            Self::ScaleSouthEast => "south-east scale handle",
            Self::ScaleSouthWest => "south-west scale handle",
        }
    }
}

fn axis_lock_status_fragment(axis_lock: Option<MoveGizmoAxis>) -> &'static str {
    match axis_lock {
        Some(MoveGizmoAxis::X) => "Axis lock X.",
        Some(MoveGizmoAxis::Y) => "Axis lock Y.",
        Some(MoveGizmoAxis::Free) => "Axis lock free.",
        None => "Axis lock off.",
    }
}

fn hit_test_transform_gizmo(
    move_gizmo: &MoveGizmo,
    rotate_scale_gizmo: &RotateScaleGizmo,
    camera: &Camera2d,
    input: TransformGizmoPointerInput,
) -> TransformGizmoPointerHit {
    let world_position = camera.screen_to_world(input.pointer_screen, input.surface_size);

    TransformGizmoPointerHit {
        world_position,
        handle: transform_gizmo_handle_at_world_point(
            move_gizmo,
            rotate_scale_gizmo,
            world_position,
        ),
    }
}

fn transform_gizmo_handle_at_world_point(
    move_gizmo: &MoveGizmo,
    rotate_scale_gizmo: &RotateScaleGizmo,
    point: [f32; 2],
) -> Option<TransformGizmoHandle> {
    let move_radius = move_gizmo.handle_size * 0.85;
    if point_hits_center(point, move_gizmo.position, move_radius) {
        return Some(TransformGizmoHandle::MoveFree);
    }

    let scale_radius = rotate_scale_gizmo.handle_size * 0.85;
    let corners = rotate_scale_gizmo.corners();
    for (handle, center) in [
        (TransformGizmoHandle::ScaleNorthWest, corners[0]),
        (TransformGizmoHandle::ScaleNorthEast, corners[1]),
        (TransformGizmoHandle::ScaleSouthEast, corners[2]),
        (TransformGizmoHandle::ScaleSouthWest, corners[3]),
    ] {
        if point_hits_center(point, center, scale_radius) {
            return Some(handle);
        }
    }

    let rotate_anchor = [
        rotate_scale_gizmo.center[0],
        rotate_scale_gizmo.center[1]
            + rotate_scale_gizmo.size[1] * 0.5
            + rotate_scale_gizmo.rotation_handle_offset,
    ];
    if point_hits_center(point, rotate_anchor, rotate_scale_gizmo.handle_size) {
        return Some(TransformGizmoHandle::Rotate);
    }

    let x_end = [
        move_gizmo.position[0] + move_gizmo.axis_length,
        move_gizmo.position[1],
    ];
    let y_end = [
        move_gizmo.position[0],
        move_gizmo.position[1] + move_gizmo.axis_length,
    ];
    let line_tolerance = move_gizmo.handle_size * 0.38;

    if point_hits_center(point, x_end, move_radius)
        || distance_to_segment(point, move_gizmo.position, x_end) <= line_tolerance
    {
        return Some(TransformGizmoHandle::MoveX);
    }

    if point_hits_center(point, y_end, move_radius)
        || distance_to_segment(point, move_gizmo.position, y_end) <= line_tolerance
    {
        return Some(TransformGizmoHandle::MoveY);
    }

    None
}

fn point_hits_center(point: [f32; 2], center: [f32; 2], radius: f32) -> bool {
    let delta_x = point[0] - center[0];
    let delta_y = point[1] - center[1];

    delta_x * delta_x + delta_y * delta_y <= radius * radius
}

fn distance_to_segment(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let segment_x = end[0] - start[0];
    let segment_y = end[1] - start[1];
    let length_squared = segment_x * segment_x + segment_y * segment_y;

    if length_squared <= f32::EPSILON {
        return ((point[0] - start[0]).powi(2) + (point[1] - start[1]).powi(2)).sqrt();
    }

    let t = (((point[0] - start[0]) * segment_x + (point[1] - start[1]) * segment_y)
        / length_squared)
        .clamp(0.0, 1.0);
    let projection = [start[0] + t * segment_x, start[1] + t * segment_y];

    ((point[0] - projection[0]).powi(2) + (point[1] - projection[1]).powi(2)).sqrt()
}

fn scale_handle_primitive(
    gizmo: &RotateScaleGizmo,
    handle: ScaleGizmoHandle,
    center: [f32; 2],
) -> OverlayPrimitive {
    OverlayPrimitive {
        id: format!("{}.scale.{}", gizmo.id, scale_handle_id(handle)),
        shape: OverlayPrimitiveShape::FilledQuad {
            center,
            size: [gizmo.handle_size, gizmo.handle_size],
        },
        style: transform_gizmo_style([0.98, 0.82, 0.22, 0.96], 1_031, handle as u8 as f32),
    }
}

fn scale_handle_id(handle: ScaleGizmoHandle) -> &'static str {
    match handle {
        ScaleGizmoHandle::NorthWest => "north-west",
        ScaleGizmoHandle::NorthEast => "north-east",
        ScaleGizmoHandle::SouthEast => "south-east",
        ScaleGizmoHandle::SouthWest => "south-west",
    }
}

fn transform_gizmo_style(color: [f32; 4], layer: i32, depth: f32) -> OverlayStyle {
    OverlayStyle {
        color,
        layer,
        depth,
    }
}

fn validate_transform_surface_size(
    surface_size: [f32; 2],
) -> Result<(), RotateScaleGizmoValidationError> {
    if surface_size
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
    {
        return Err(RotateScaleGizmoValidationError::InvalidSurfaceSize);
    }

    Ok(())
}

fn normalize_radians(radians: f32) -> f32 {
    let mut normalized = radians;

    while normalized > std::f32::consts::PI {
        normalized -= std::f32::consts::TAU;
    }

    while normalized < -std::f32::consts::PI {
        normalized += std::f32::consts::TAU;
    }

    normalized
}

impl Camera2d {
    pub fn validate(&self) -> Result<(), Camera2dValidationError> {
        if self.position.iter().any(|value| !value.is_finite()) {
            return Err(Camera2dValidationError::InvalidPosition);
        }

        if self
            .viewport_size
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return Err(Camera2dValidationError::InvalidViewportSize);
        }

        if !self.zoom.is_finite() || self.zoom <= 0.0 {
            return Err(Camera2dValidationError::InvalidZoom);
        }

        Ok(())
    }

    pub fn world_to_clip(&self, position: [f32; 2]) -> [f32; 2] {
        let viewport_size = self.effective_viewport_size();

        [
            (position[0] - self.position[0]) / (viewport_size[0] * 0.5),
            (position[1] - self.position[1]) / (viewport_size[1] * 0.5),
        ]
    }

    pub fn world_size_to_clip(&self, size: [f32; 2]) -> [f32; 2] {
        let viewport_size = self.effective_viewport_size();

        [
            size[0] / (viewport_size[0] * 0.5),
            size[1] / (viewport_size[1] * 0.5),
        ]
    }

    pub fn clip_to_world(&self, position: [f32; 2]) -> [f32; 2] {
        let viewport_size = self.effective_viewport_size();

        [
            self.position[0] + position[0] * viewport_size[0] * 0.5,
            self.position[1] + position[1] * viewport_size[1] * 0.5,
        ]
    }

    pub fn screen_to_world(&self, position: [f32; 2], surface_size: [f32; 2]) -> [f32; 2] {
        let width = surface_size[0].max(1.0);
        let height = surface_size[1].max(1.0);
        let clip = [
            (position[0] / width) * 2.0 - 1.0,
            1.0 - (position[1] / height) * 2.0,
        ];

        self.clip_to_world(clip)
    }

    pub fn screen_delta_to_world_delta(
        &self,
        screen_delta: [f32; 2],
        surface_size: [f32; 2],
    ) -> [f32; 2] {
        let viewport_size = self.effective_viewport_size();
        let width = surface_size[0].max(1.0);
        let height = surface_size[1].max(1.0);

        [
            screen_delta[0] / width * viewport_size[0],
            -screen_delta[1] / height * viewport_size[1],
        ]
    }

    fn effective_viewport_size(&self) -> [f32; 2] {
        [
            self.viewport_size[0] / self.zoom,
            self.viewport_size[1] / self.zoom,
        ]
    }
}

impl TextureAtlas {
    pub fn validate(&self) -> Result<(), TextureAtlasValidationError> {
        if self.id.trim().is_empty() {
            return Err(TextureAtlasValidationError::EmptyAtlasId);
        }

        if self.size.width == 0 || self.size.height == 0 {
            return Err(TextureAtlasValidationError::InvalidAtlasSize);
        }

        let mut sprite_ids = std::collections::HashSet::new();

        for sprite in &self.sprites {
            if sprite.id.trim().is_empty() {
                return Err(TextureAtlasValidationError::EmptySpriteId);
            }

            if !sprite_ids.insert(sprite.id.as_str()) {
                return Err(TextureAtlasValidationError::DuplicateSpriteId {
                    id: sprite.id.clone(),
                });
            }

            if sprite.source_rect.width == 0 || sprite.source_rect.height == 0 {
                return Err(TextureAtlasValidationError::InvalidSpriteRect {
                    id: sprite.id.clone(),
                });
            }

            let Some(end_x) = sprite.source_rect.x.checked_add(sprite.source_rect.width) else {
                return Err(TextureAtlasValidationError::SpriteRectOutOfBounds {
                    id: sprite.id.clone(),
                });
            };
            let Some(end_y) = sprite.source_rect.y.checked_add(sprite.source_rect.height) else {
                return Err(TextureAtlasValidationError::SpriteRectOutOfBounds {
                    id: sprite.id.clone(),
                });
            };

            if end_x > self.size.width || end_y > self.size.height {
                return Err(TextureAtlasValidationError::SpriteRectOutOfBounds {
                    id: sprite.id.clone(),
                });
            }
        }

        Ok(())
    }
}

pub fn native_renderer_plan() -> NativeRendererPlan {
    NativeRendererPlan {
        backend: RenderBackend::NativeGpu {
            api: "wgpu native preview spike".to_string(),
        },
        preview_strategy: "Native preview/playtest window first, embedded viewport later"
            .to_string(),
        owns_gpu: true,
        capabilities: vec![
            RenderCapability::SpriteBatching,
            RenderCapability::TileMaps,
            RenderCapability::Cameras,
            RenderCapability::EditorOverlays,
            RenderCapability::NativePreviewWindow,
            RenderCapability::GpuLightMaskPreview,
            RenderCapability::LightingPlanned,
            RenderCapability::ParticlesPlanned,
        ],
        constraints: vec![
            RendererConstraint::NativeSurfaceOwnsGpuLifecycle,
            RendererConstraint::EditorSendsSerializableSceneData,
            RendererConstraint::EmbeddedViewportDeferred,
        ],
    }
}

pub fn preview_camera(scene: &PreviewScene) -> Camera2d {
    Camera2d {
        position: [0.0, 0.0],
        viewport_size: [
            scene.grid.world_width * 1.16,
            scene.grid.world_height * 1.16,
        ],
        zoom: 1.0,
    }
}

pub fn preview_snapshot(scene: &PreviewScene, elapsed_seconds: f32) -> PreviewSnapshot {
    PreviewSnapshot {
        schema_version: PREVIEW_SNAPSHOT_SCHEMA_VERSION,
        source: "tiles-engine.desktop.dev".to_string(),
        scene: *scene,
        camera: preview_camera(scene),
        scene_batch: preview_sprite_batch(scene, elapsed_seconds),
        editor_overlay_batch: preview_editor_overlay_batch(scene, elapsed_seconds),
        lighting: sample_preview_lighting(),
    }
}

pub fn preview_texture_atlas() -> TextureAtlas {
    TextureAtlas {
        id: "preview.generated".to_string(),
        size: TextureSize {
            width: 4,
            height: 1,
        },
        sampling: TextureSampling::nearest(),
        sprites: vec![
            TextureAtlasSprite {
                id: "tile.checker.a".to_string(),
                source_rect: TextureRect {
                    x: 0,
                    y: 0,
                    width: 1,
                    height: 1,
                },
            },
            TextureAtlasSprite {
                id: "tile.checker.b".to_string(),
                source_rect: TextureRect {
                    x: 1,
                    y: 0,
                    width: 1,
                    height: 1,
                },
            },
            TextureAtlasSprite {
                id: "sprite.hero.placeholder".to_string(),
                source_rect: TextureRect {
                    x: 2,
                    y: 0,
                    width: 1,
                    height: 1,
                },
            },
            TextureAtlasSprite {
                id: "overlay.selection".to_string(),
                source_rect: TextureRect {
                    x: 3,
                    y: 0,
                    width: 1,
                    height: 1,
                },
            },
        ],
    }
}

pub fn preview_overlay_texture_atlas() -> TextureAtlas {
    TextureAtlas {
        id: PREVIEW_OVERLAY_ATLAS_ID.to_string(),
        size: TextureSize {
            width: 1,
            height: 1,
        },
        sampling: TextureSampling::nearest(),
        sprites: vec![TextureAtlasSprite {
            id: PREVIEW_OVERLAY_SPRITE_ID.to_string(),
            source_rect: TextureRect {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            },
        }],
    }
}

pub fn preview_text_texture_atlas() -> TextureAtlas {
    let glyphs = preview_bitmap_font_glyphs();
    let cell_width = PREVIEW_TEXT_GLYPH_WIDTH + PREVIEW_TEXT_GLYPH_PADDING;

    TextureAtlas {
        id: PREVIEW_TEXT_ATLAS_ID.to_string(),
        size: TextureSize {
            width: glyphs.len() as u32 * cell_width,
            height: PREVIEW_TEXT_GLYPH_HEIGHT,
        },
        sampling: TextureSampling::nearest(),
        sprites: glyphs
            .into_iter()
            .map(|glyph| TextureAtlasSprite {
                id: glyph.sprite_id,
                source_rect: glyph.source_rect,
            })
            .collect(),
    }
}

pub fn preview_sdf_text_texture_atlas() -> TextureAtlas {
    let glyphs = preview_sdf_font_glyphs();
    let cell_width = PREVIEW_SDF_TEXT_GLYPH_SIZE + PREVIEW_SDF_TEXT_GLYPH_PADDING;

    TextureAtlas {
        id: PREVIEW_SDF_TEXT_ATLAS_ID.to_string(),
        size: TextureSize {
            width: glyphs.len() as u32 * cell_width,
            height: PREVIEW_SDF_TEXT_GLYPH_SIZE,
        },
        sampling: TextureSampling::linear(),
        sprites: glyphs
            .into_iter()
            .map(|glyph| TextureAtlasSprite {
                id: glyph.sprite_id,
                source_rect: glyph.source_rect,
            })
            .collect(),
    }
}

pub fn preview_bitmap_font_glyphs() -> Vec<PreviewBitmapGlyph> {
    let cell_width = PREVIEW_TEXT_GLYPH_WIDTH + PREVIEW_TEXT_GLYPH_PADDING;

    PREVIEW_TEXT_SUPPORTED_CHARS
        .chars()
        .enumerate()
        .map(|(index, character)| PreviewBitmapGlyph {
            character,
            sprite_id: text_glyph_sprite_id(character),
            source_rect: TextureRect {
                x: index as u32 * cell_width,
                y: 0,
                width: PREVIEW_TEXT_GLYPH_WIDTH,
                height: PREVIEW_TEXT_GLYPH_HEIGHT,
            },
            advance: PREVIEW_TEXT_GLYPH_WIDTH as f32 + PREVIEW_TEXT_GLYPH_PADDING as f32,
        })
        .collect()
}

pub fn preview_sdf_font_glyphs() -> Vec<PreviewSdfGlyph> {
    let cell_width = PREVIEW_SDF_TEXT_GLYPH_SIZE + PREVIEW_SDF_TEXT_GLYPH_PADDING;

    PREVIEW_TEXT_SUPPORTED_CHARS
        .chars()
        .enumerate()
        .map(|(index, character)| PreviewSdfGlyph {
            character,
            sprite_id: sdf_glyph_sprite_id(character),
            source_rect: TextureRect {
                x: index as u32 * cell_width,
                y: 0,
                width: PREVIEW_SDF_TEXT_GLYPH_SIZE,
                height: PREVIEW_SDF_TEXT_GLYPH_SIZE,
            },
            plane_bounds: [0.0, 0.0, 5.0 / 7.0, 1.0],
            advance: 5.0 / 7.0 + 0.18,
            spread_pixels: PREVIEW_SDF_TEXT_SPREAD_PIXELS,
        })
        .collect()
}

pub fn preview_text_atlas_pixels() -> Vec<u8> {
    let atlas = preview_text_texture_atlas();
    let mut pixels = vec![0; atlas.size.width as usize * atlas.size.height as usize * 4];

    for glyph in preview_bitmap_font_glyphs() {
        let rows = bitmap_rows_for_character(glyph.character);

        for (row, mask) in rows.into_iter().enumerate() {
            for column in 0..PREVIEW_TEXT_GLYPH_WIDTH {
                let bit = 1 << (PREVIEW_TEXT_GLYPH_WIDTH - 1 - column);
                if mask & bit == 0 {
                    continue;
                }

                let x = glyph.source_rect.x + column;
                let y = glyph.source_rect.y + row as u32;
                let index = ((y * atlas.size.width + x) * 4) as usize;
                pixels[index..index + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
    }

    pixels
}

pub fn preview_sdf_text_atlas_pixels() -> Vec<u8> {
    let atlas = preview_sdf_text_texture_atlas();
    let mut pixels = vec![0; atlas.size.width as usize * atlas.size.height as usize * 4];

    for glyph in preview_sdf_font_glyphs() {
        let rows = bitmap_rows_for_character(glyph.character);

        for row in 0..PREVIEW_SDF_TEXT_GLYPH_SIZE {
            for column in 0..PREVIEW_SDF_TEXT_GLYPH_SIZE {
                let alpha = sdf_alpha_for_bitmap(rows, column, row);
                let x = glyph.source_rect.x + column;
                let y = glyph.source_rect.y + row;
                let index = ((y * atlas.size.width + x) * 4) as usize;
                pixels[index..index + 4].copy_from_slice(&[255, 255, 255, alpha]);
            }
        }
    }

    pixels
}

pub fn preview_texture_atlases() -> Vec<TextureAtlas> {
    vec![
        preview_texture_atlas(),
        preview_overlay_texture_atlas(),
        preview_text_texture_atlas(),
    ]
}

pub fn preview_editor_overlay_batch(scene: &PreviewScene, elapsed_seconds: f32) -> SpriteBatch {
    let sprite_position = sprite_position(scene, elapsed_seconds);
    let sprite_size = scene.sprite.size;
    let outline_thickness = 0.014;

    OverlayPrimitiveBatch {
        id: "preview.editor-overlay".to_string(),
        primitives: vec![
            OverlayPrimitive {
                id: "preview.overlay.selection".to_string(),
                shape: OverlayPrimitiveShape::RectOutline {
                    center: sprite_position,
                    size: sprite_size,
                    thickness: outline_thickness,
                },
                style: OverlayStyle {
                    color: [1.0, 0.92, 0.42, 0.96],
                    layer: 1_000,
                    depth: 0.0,
                },
            },
            OverlayPrimitive {
                id: "preview.overlay.origin".to_string(),
                shape: OverlayPrimitiveShape::Crosshair {
                    center: [0.0, 0.0],
                    size: 0.34,
                    thickness: 0.008,
                },
                style: OverlayStyle {
                    color: [1.0, 1.0, 1.0, 0.68],
                    layer: 1_001,
                    depth: 1.0,
                },
            },
        ],
    }
    .to_sprite_batch()
    .expect("preview overlay primitives should convert")
}

pub fn preview_editor_text_label_batch(
    scene: &PreviewScene,
    elapsed_seconds: f32,
) -> OverlayTextLabelBatch {
    let sprite_position = sprite_position(scene, elapsed_seconds);

    OverlayTextLabelBatch {
        id: "preview.editor-text".to_string(),
        labels: vec![
            OverlayTextLabel {
                id: "preview.text.selection-name".to_string(),
                text: "Hero".to_string(),
                anchor: OverlayTextAnchor::World {
                    position: [
                        sprite_position[0] - scene.sprite.size[0] * 0.5,
                        sprite_position[1] + scene.sprite.size[1] * 0.84,
                    ],
                },
                color: [1.0, 0.96, 0.68, 0.96],
                layer: 1_002,
                depth: 0.0,
                scale: OverlayTextScale::Screen {
                    glyph_height_pixels: 12.0,
                },
            },
            OverlayTextLabel {
                id: "preview.text.origin-label".to_string(),
                text: "(0,0)".to_string(),
                anchor: OverlayTextAnchor::World {
                    position: [0.05, -0.08],
                },
                color: [1.0, 1.0, 1.0, 0.72],
                layer: 1_002,
                depth: 0.1,
                scale: OverlayTextScale::Screen {
                    glyph_height_pixels: 10.0,
                },
            },
        ],
    }
}

pub fn sample_preview_lighting() -> PreviewLighting {
    PreviewLighting {
        ambient_color: [1.0, 1.0, 1.0],
        ambient_intensity: 0.16,
        lights: vec![
            PreviewLight::point(
                "light.street-lamp",
                [0.34, 0.24, 1.8],
                [1.0, 0.82, 0.55],
                1.25,
                0.54,
                PreviewLightFalloff::Smooth,
            ),
            PreviewLight::cone(
                "light.player-flashlight",
                [-0.48, -0.12, 1.0],
                0.0,
                35.0,
                [0.78, 0.9, 1.0],
                1.6,
                0.94,
                PreviewLightFalloff::Smooth,
            ),
        ],
        occluders: vec![
            PreviewLightOccluder {
                id: "occluder.stone-wall".to_string(),
                shape: PreviewLightOccluderShape::Rect {
                    center: [0.56, 0.12, 0.0],
                    width: 0.08,
                    height: 0.44,
                },
                opacity: 0.8,
            },
            PreviewLightOccluder {
                id: "occluder.round-column".to_string(),
                shape: PreviewLightOccluderShape::Circle {
                    center: [0.14, -0.12, 0.0],
                    radius: 0.08,
                },
                opacity: 0.75,
            },
        ],
        probes: vec![
            PreviewLightProbe {
                id: "probe.lamp-center".to_string(),
                position: [0.34, 0.24, 0.0],
                ambient_level: 0.16,
                direct_level: 1.0,
                total_level: 1.0,
            },
            PreviewLightProbe {
                id: "probe.flashlight-beam".to_string(),
                position: [0.18, -0.12, 0.0],
                ambient_level: 0.16,
                direct_level: 0.72,
                total_level: 0.88,
            },
        ],
    }
}

pub fn preview_lighting_overlay_batch(lighting: &PreviewLighting) -> SpriteBatch {
    const LIGHT_LAYER: i32 = 700;
    const OCCLUDER_LAYER: i32 = 710;
    const PROBE_LAYER: i32 = 720;

    let mut instances = Vec::new();

    for light in lighting.lights.iter().filter(|light| light.enabled) {
        match light.kind {
            PreviewLightKind::Point => {
                push_point_light_overlay(&mut instances, light, LIGHT_LAYER);
            }
            PreviewLightKind::Cone => {
                push_cone_light_overlay(&mut instances, light, LIGHT_LAYER);
            }
        }
    }

    for occluder in &lighting.occluders {
        push_occluder_overlay(&mut instances, occluder, OCCLUDER_LAYER);
    }

    for probe in &lighting.probes {
        push_probe_overlay(&mut instances, probe, PROBE_LAYER);
    }

    SpriteBatch {
        schema_version: SPRITE_BATCH_SCHEMA_VERSION,
        id: "preview.lighting-overlay".to_string(),
        instances,
    }
}

pub fn preview_sprite_batch(scene: &PreviewScene, elapsed_seconds: f32) -> SpriteBatch {
    let columns = scene.grid.columns.max(1);
    let rows = scene.grid.rows.max(1);
    let cell_width = scene.grid.world_width / columns as f32;
    let cell_height = scene.grid.world_height / rows as f32;
    let start_x = -scene.grid.world_width / 2.0 + cell_width / 2.0;
    let start_y = -scene.grid.world_height / 2.0 + cell_height / 2.0;
    let mut instances = Vec::with_capacity(columns as usize * rows as usize + 1);

    for row in 0..rows {
        for column in 0..columns {
            let checker = (row + column) % 2 == 0;
            let blue_tint = column as f32 / columns as f32;
            let green_tint = row as f32 / rows as f32;

            instances.push(SpriteInstance {
                id: format!("preview.tile.{column}.{row}"),
                source: SpriteSourceRef {
                    atlas_id: "preview.generated".to_string(),
                    sprite_id: if checker {
                        "tile.checker.a".to_string()
                    } else {
                        "tile.checker.b".to_string()
                    },
                    source_rect: Some(if checker {
                        TextureRect {
                            x: 0,
                            y: 0,
                            width: 1,
                            height: 1,
                        }
                    } else {
                        TextureRect {
                            x: 1,
                            y: 0,
                            width: 1,
                            height: 1,
                        }
                    }),
                },
                position: [
                    start_x + column as f32 * cell_width,
                    start_y + row as f32 * cell_height,
                ],
                size: [cell_width * 0.94, cell_height * 0.94],
                layer: 0,
                depth: row as f32 + column as f32 * 0.001,
                tint: if checker {
                    [0.18, 0.48 + green_tint * 0.16, 0.38 + blue_tint * 0.22, 1.0]
                } else {
                    [0.16, 0.40 + green_tint * 0.14, 0.32 + blue_tint * 0.18, 1.0]
                },
                flip_x: false,
                flip_y: false,
                rotation_radians: 0.0,
            });
        }
    }

    instances.push(SpriteInstance {
        id: "preview.sprite.hero".to_string(),
        source: SpriteSourceRef {
            atlas_id: "preview.generated".to_string(),
            sprite_id: "sprite.hero.placeholder".to_string(),
            source_rect: Some(TextureRect {
                x: 2,
                y: 0,
                width: 1,
                height: 1,
            }),
        },
        position: sprite_position(scene, elapsed_seconds),
        size: scene.sprite.size,
        layer: 10,
        depth: 0.0,
        tint: scene.sprite.color,
        flip_x: false,
        flip_y: false,
        rotation_radians: 0.0,
    });

    SpriteBatch {
        schema_version: SPRITE_BATCH_SCHEMA_VERSION,
        id: "preview.sprite-batch".to_string(),
        instances,
    }
}

fn overlay_source_ref() -> SpriteSourceRef {
    SpriteSourceRef {
        atlas_id: PREVIEW_OVERLAY_ATLAS_ID.to_string(),
        sprite_id: PREVIEW_OVERLAY_SPRITE_ID.to_string(),
        source_rect: Some(TextureRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        }),
    }
}

fn text_glyph_source_ref(character: char) -> SpriteSourceRef {
    SpriteSourceRef {
        atlas_id: PREVIEW_TEXT_ATLAS_ID.to_string(),
        sprite_id: text_glyph_sprite_id(character),
        source_rect: preview_bitmap_font_glyphs()
            .into_iter()
            .find(|glyph| glyph.character == character)
            .map(|glyph| glyph.source_rect),
    }
}

fn sdf_alpha_for_bitmap(rows: [u8; 7], column: u32, row: u32) -> u8 {
    let sample_x = (column as f32 + 0.5) * PREVIEW_TEXT_GLYPH_WIDTH as f32
        / PREVIEW_SDF_TEXT_GLYPH_SIZE as f32;
    let sample_y =
        (row as f32 + 0.5) * PREVIEW_TEXT_GLYPH_HEIGHT as f32 / PREVIEW_SDF_TEXT_GLYPH_SIZE as f32;
    let inside = bitmap_sample(rows, sample_x.floor() as u32, sample_y.floor() as u32);
    let mut nearest_opposite = f32::MAX;

    for bitmap_y in 0..PREVIEW_TEXT_GLYPH_HEIGHT {
        for bitmap_x in 0..PREVIEW_TEXT_GLYPH_WIDTH {
            if bitmap_sample(rows, bitmap_x, bitmap_y) == inside {
                continue;
            }

            let center_x = bitmap_x as f32 + 0.5;
            let center_y = bitmap_y as f32 + 0.5;
            let distance = ((sample_x - center_x).powi(2) + (sample_y - center_y).powi(2)).sqrt()
                * PREVIEW_SDF_TEXT_GLYPH_SIZE as f32
                / PREVIEW_TEXT_GLYPH_HEIGHT as f32;
            nearest_opposite = nearest_opposite.min(distance);
        }
    }

    if nearest_opposite == f32::MAX {
        return if inside { 255 } else { 0 };
    }

    let signed_distance = if inside {
        nearest_opposite
    } else {
        -nearest_opposite
    };
    let normalized =
        (0.5 + signed_distance / (PREVIEW_SDF_TEXT_SPREAD_PIXELS * 2.0)).clamp(0.0, 1.0);

    (normalized * 255.0).round() as u8
}

fn bitmap_sample(rows: [u8; 7], column: u32, row: u32) -> bool {
    if column >= PREVIEW_TEXT_GLYPH_WIDTH || row >= PREVIEW_TEXT_GLYPH_HEIGHT {
        return false;
    }

    let bit = 1 << (PREVIEW_TEXT_GLYPH_WIDTH - 1 - column);
    rows[row as usize] & bit != 0
}

fn canonical_text_character(character: char) -> Option<char> {
    let canonical = if character.is_ascii_lowercase() {
        character.to_ascii_uppercase()
    } else {
        character
    };

    PREVIEW_TEXT_SUPPORTED_CHARS
        .contains(canonical)
        .then_some(canonical)
}

fn text_glyph_sprite_id(character: char) -> String {
    let suffix = match character {
        ' ' => "space".to_string(),
        '.' => "period".to_string(),
        ',' => "comma".to_string(),
        ':' => "colon".to_string(),
        ';' => "semicolon".to_string(),
        '!' => "bang".to_string(),
        '?' => "question".to_string(),
        '-' => "dash".to_string(),
        '_' => "underscore".to_string(),
        '/' => "slash".to_string(),
        '#' => "hash".to_string(),
        '(' => "paren-left".to_string(),
        ')' => "paren-right".to_string(),
        '[' => "bracket-left".to_string(),
        ']' => "bracket-right".to_string(),
        '+' => "plus".to_string(),
        other => other.to_string(),
    };

    format!("glyph.{suffix}")
}

fn sdf_glyph_sprite_id(character: char) -> String {
    let suffix = match character {
        ' ' => "space".to_string(),
        '.' => "period".to_string(),
        ',' => "comma".to_string(),
        ':' => "colon".to_string(),
        ';' => "semicolon".to_string(),
        '!' => "exclamation".to_string(),
        '?' => "question".to_string(),
        '-' => "dash".to_string(),
        '_' => "underscore".to_string(),
        '/' => "slash".to_string(),
        '#' => "hash".to_string(),
        '(' => "left-paren".to_string(),
        ')' => "right-paren".to_string(),
        '[' => "left-bracket".to_string(),
        ']' => "right-bracket".to_string(),
        '+' => "plus".to_string(),
        other => other.to_string(),
    };

    format!("sdf.glyph.{suffix}")
}

fn overlay_sprite_instance(
    id: String,
    position: [f32; 2],
    size: [f32; 2],
    style: OverlayStyle,
    depth_offset: f32,
) -> SpriteInstance {
    SpriteInstance {
        id,
        source: overlay_source_ref(),
        position,
        size,
        layer: style.layer,
        depth: style.depth + depth_offset,
        tint: style.color,
        flip_x: false,
        flip_y: false,
        rotation_radians: 0.0,
    }
}

fn push_point_light_overlay(instances: &mut Vec<SpriteInstance>, light: &PreviewLight, layer: i32) {
    let rings = [(1.0, 0.86), (0.68, 0.56), (0.38, 0.26), (0.18, 0.04)];

    for (index, (size_fraction, sample_distance)) in rings.into_iter().enumerate() {
        let alpha = light_overlay_alpha(light.intensity, light.falloff, sample_distance, 0.2);
        instances.push(overlay_sprite_instance(
            format!("preview.light.{}.point-ring-{index}", light.id),
            [light.position[0], light.position[1]],
            [
                light.radius * 2.0 * size_fraction,
                light.radius * 2.0 * size_fraction,
            ],
            OverlayStyle {
                color: light_overlay_color(light, alpha),
                layer,
                depth: index as f32 * 0.001,
            },
            0.0,
        ));
    }
}

fn push_cone_light_overlay(instances: &mut Vec<SpriteInstance>, light: &PreviewLight, layer: i32) {
    const SEGMENTS: usize = 5;

    let direction = light.direction_degrees.unwrap_or(0.0).to_radians();
    let direction_vector = [direction.cos(), direction.sin()];
    let cone_angle = light.cone_angle_degrees.unwrap_or(45.0).to_radians();
    let half_width_multiplier = (cone_angle * 0.5).tan().abs();
    let segment_length = light.radius / SEGMENTS as f32;

    for index in 0..SEGMENTS {
        let progress = (index as f32 + 0.5) / SEGMENTS as f32;
        let distance = light.radius * progress;
        let center = [
            light.position[0] + direction_vector[0] * distance,
            light.position[1] + direction_vector[1] * distance,
        ];
        let beam_width = (distance * half_width_multiplier * 2.0).max(segment_length * 0.42);
        let size = rotated_rect_bounds(segment_length * 0.96, beam_width, direction_vector);
        let alpha = light_overlay_alpha(light.intensity, light.falloff, progress, 0.24);

        instances.push(overlay_sprite_instance(
            format!("preview.light.{}.cone-segment-{index}", light.id),
            center,
            size,
            OverlayStyle {
                color: light_overlay_color(light, alpha),
                layer,
                depth: 0.1 + index as f32 * 0.001,
            },
            0.0,
        ));
    }
}

fn push_occluder_overlay(
    instances: &mut Vec<SpriteInstance>,
    occluder: &PreviewLightOccluder,
    layer: i32,
) {
    let color = [
        0.02,
        0.025,
        0.035,
        (0.2 + occluder.opacity * 0.38).clamp(0.0, 0.72),
    ];

    match occluder.shape {
        PreviewLightOccluderShape::None => {}
        PreviewLightOccluderShape::Rect {
            center,
            width,
            height,
        } => instances.push(overlay_sprite_instance(
            format!("preview.light-occluder.{}", occluder.id),
            [center[0], center[1]],
            [width, height],
            OverlayStyle {
                color,
                layer,
                depth: 0.0,
            },
            0.0,
        )),
        PreviewLightOccluderShape::Circle { center, radius } => {
            instances.push(overlay_sprite_instance(
                format!("preview.light-occluder.{}", occluder.id),
                [center[0], center[1]],
                [radius * 2.0, radius * 2.0],
                OverlayStyle {
                    color,
                    layer,
                    depth: 0.0,
                },
                0.0,
            ));
        }
    }
}

fn push_probe_overlay(instances: &mut Vec<SpriteInstance>, probe: &PreviewLightProbe, layer: i32) {
    let level = probe.total_level.clamp(0.0, 1.0);

    instances.push(overlay_sprite_instance(
        format!("preview.light-probe.{}", probe.id),
        [probe.position[0], probe.position[1]],
        [0.05, 0.05],
        OverlayStyle {
            color: [1.0 - level, level, 0.2, 0.86],
            layer,
            depth: 0.0,
        },
        0.0,
    ));
}

fn rotated_rect_bounds(length: f32, width: f32, direction_vector: [f32; 2]) -> [f32; 2] {
    let abs_x = direction_vector[0].abs();
    let abs_y = direction_vector[1].abs();

    [
        (length * abs_x + width * abs_y).max(0.01),
        (length * abs_y + width * abs_x).max(0.01),
    ]
}

fn light_overlay_color(light: &PreviewLight, alpha: f32) -> [f32; 4] {
    [
        light.color[0],
        light.color[1],
        light.color[2],
        alpha.clamp(0.0, 1.0),
    ]
}

fn light_overlay_alpha(
    intensity: f32,
    falloff: PreviewLightFalloff,
    normalized_distance: f32,
    base_alpha: f32,
) -> f32 {
    let strength = preview_falloff_strength(falloff, normalized_distance.clamp(0.0, 1.0));
    (base_alpha * intensity.max(0.0) * strength).clamp(0.02, 0.46)
}

fn preview_falloff_strength(falloff: PreviewLightFalloff, normalized_distance: f32) -> f32 {
    let remaining = 1.0 - normalized_distance;

    match falloff {
        PreviewLightFalloff::Linear => remaining,
        PreviewLightFalloff::Smooth => remaining * remaining * (3.0 - 2.0 * remaining),
        PreviewLightFalloff::InverseSquared => {
            let inverse = 1.0 / (1.0 + normalized_distance * normalized_distance * 8.0);
            remaining * inverse
        }
    }
}

fn bitmap_rows_for_character(character: char) -> [u8; 7] {
    match character {
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b01111,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01111, 0b10000, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b11110,
        ],
        '6' => [
            0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110,
        ],
        ' ' => [0, 0, 0, 0, 0, 0, 0],
        '.' => [0, 0, 0, 0, 0, 0b00100, 0b00100],
        ',' => [0, 0, 0, 0, 0, 0b00100, 0b01000],
        ':' => [0, 0b00100, 0b00100, 0, 0b00100, 0b00100, 0],
        ';' => [0, 0b00100, 0b00100, 0, 0b00100, 0b00100, 0b01000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0, 0b00100],
        '?' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0, 0b00100],
        '-' => [0, 0, 0, 0b11111, 0, 0, 0],
        '_' => [0, 0, 0, 0, 0, 0, 0b11111],
        '/' => [
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ],
        '#' => [
            0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010,
        ],
        '(' => [
            0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010,
        ],
        ')' => [
            0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000,
        ],
        '[' => [
            0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110,
        ],
        ']' => [
            0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110,
        ],
        '+' => [0, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0],
        _ => [
            0b11111, 0b10001, 0b00110, 0b00100, 0b00110, 0b10001, 0b11111,
        ],
    }
}

fn line_rect(
    id: &str,
    start: [f32; 2],
    end: [f32; 2],
    thickness: f32,
) -> Result<([f32; 2], [f32; 2], f32), OverlayPrimitiveValidationError> {
    const EPSILON: f32 = 0.0001;

    let delta_x = end[0] - start[0];
    let delta_y = end[1] - start[1];
    let length = (delta_x * delta_x + delta_y * delta_y).sqrt();

    if length <= EPSILON {
        return Err(OverlayPrimitiveValidationError::InvalidSize { id: id.to_string() });
    }

    Ok((
        [(start[0] + end[0]) * 0.5, (start[1] + end[1]) * 0.5],
        [length, thickness],
        delta_y.atan2(delta_x),
    ))
}

fn validate_point(id: &str, point: [f32; 2]) -> Result<(), OverlayPrimitiveValidationError> {
    if point.iter().any(|value| !value.is_finite()) {
        return Err(OverlayPrimitiveValidationError::InvalidPoint { id: id.to_string() });
    }

    Ok(())
}

fn validate_size(id: &str, size: [f32; 2]) -> Result<(), OverlayPrimitiveValidationError> {
    if size.iter().any(|value| !value.is_finite() || *value <= 0.0) {
        return Err(OverlayPrimitiveValidationError::InvalidSize { id: id.to_string() });
    }

    Ok(())
}

fn validate_thickness(id: &str, thickness: f32) -> Result<(), OverlayPrimitiveValidationError> {
    if !thickness.is_finite() || thickness <= 0.0 {
        return Err(OverlayPrimitiveValidationError::InvalidThickness { id: id.to_string() });
    }

    Ok(())
}

fn is_finite_point3(point: [f32; 3]) -> bool {
    point.iter().all(|value| value.is_finite())
}

fn is_unit_rgb(color: [f32; 3]) -> bool {
    color.iter().all(|value| is_unit_level(*value))
}

fn is_unit_level(value: f32) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

pub fn default_preview_scene() -> PreviewScene {
    PreviewScene {
        grid: TileGridPreview {
            columns: 16,
            rows: 10,
            world_width: 1.8,
            world_height: 1.45,
        },
        sprite: SpritePreview {
            size: [0.12, 0.16],
            color: [0.95, 0.35, 0.18, 1.0],
            path: SpriteMotionPath {
                horizontal_amplitude: 0.62,
                vertical_amplitude: 0.16,
                seconds_per_loop: 3.2,
            },
        },
    }
}

pub fn sprite_position(scene: &PreviewScene, elapsed_seconds: f32) -> [f32; 2] {
    let progress = (elapsed_seconds / scene.sprite.path.seconds_per_loop) * std::f32::consts::TAU;

    [
        progress.sin() * scene.sprite.path.horizontal_amplitude,
        progress.cos() * scene.sprite.path.vertical_amplitude,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renderer_plan_is_native_gpu_owned() {
        let plan = native_renderer_plan();

        assert!(plan.owns_gpu);
        assert_eq!(
            plan.backend_summary(),
            "Native Rust GPU renderer (wgpu native preview spike)"
        );
        assert!(plan
            .capabilities
            .contains(&RenderCapability::SpriteBatching));
        assert!(plan.capabilities.contains(&RenderCapability::TileMaps));
        assert!(plan
            .capabilities
            .contains(&RenderCapability::NativePreviewWindow));
        assert!(plan
            .capabilities
            .contains(&RenderCapability::GpuLightMaskPreview));
        assert!(plan
            .constraints
            .contains(&RendererConstraint::EmbeddedViewportDeferred));
    }

    #[test]
    fn renderer_plan_serializes_for_editor_status() {
        let json = serde_json::to_string(&native_renderer_plan()).expect("plan should serialize");

        assert!(json.contains("nativeGpu"));
        assert!(json.contains("ownsGpu"));
        assert!(json.contains("constraints"));
    }

    #[test]
    fn preview_scene_has_moving_sprite_and_tile_grid() {
        let scene = default_preview_scene();
        let start = sprite_position(&scene, 0.0);
        let middle = sprite_position(&scene, scene.sprite.path.seconds_per_loop * 0.25);

        assert_eq!(scene.grid.columns, 16);
        assert_eq!(scene.grid.rows, 10);
        assert_ne!(start, middle);
        assert!(scene.sprite.size[0] > 0.0);
    }

    #[test]
    fn preview_camera_validates_and_projects_world_space() {
        let scene = default_preview_scene();
        let camera = preview_camera(&scene);

        camera.validate().expect("preview camera should validate");
        assert_eq!(camera.world_to_clip(camera.position), [0.0, 0.0]);

        let right_edge = camera.world_to_clip([camera.viewport_size[0] * 0.5, 0.0]);
        assert_eq!(right_edge, [1.0, 0.0]);
    }

    #[test]
    fn camera_validation_rejects_invalid_zoom() {
        let mut camera = preview_camera(&default_preview_scene());
        camera.zoom = 0.0;

        assert!(matches!(
            camera.validate(),
            Err(Camera2dValidationError::InvalidZoom)
        ));
    }

    #[test]
    fn camera_model_serializes_for_editor_transfer() {
        let json = serde_json::to_string(&preview_camera(&default_preview_scene()))
            .expect("camera should serialize");

        assert!(json.contains("viewportSize"));
        assert!(json.contains("zoom"));
    }

    #[test]
    fn preview_snapshot_serializes_scene_camera_and_batches() {
        let scene = default_preview_scene();
        let snapshot = preview_snapshot(&scene, 0.0);
        let json = serde_json::to_string(&snapshot).expect("snapshot should serialize");

        snapshot
            .validate()
            .expect("generated preview snapshot should validate");
        assert_eq!(snapshot.schema_version, PREVIEW_SNAPSHOT_SCHEMA_VERSION);
        assert_eq!(snapshot.scene, scene);
        assert_eq!(
            snapshot.scene_batch.instances.len(),
            scene.grid.columns as usize * scene.grid.rows as usize + 1
        );
        assert_eq!(snapshot.lighting.lights.len(), 2);
        assert!(json.contains("sceneBatch"));
        assert!(json.contains("editorOverlayBatch"));
        assert!(json.contains("lighting"));
        assert!(json.contains("light.street-lamp"));
    }

    #[test]
    fn preview_snapshot_rejects_unsupported_schema_version() {
        let mut snapshot = preview_snapshot(&default_preview_scene(), 0.0);
        snapshot.schema_version = PREVIEW_SNAPSHOT_SCHEMA_VERSION + 1;

        assert!(matches!(
            snapshot.validate(),
            Err(PreviewSnapshotValidationError::UnsupportedSchemaVersion { actual })
                if actual == PREVIEW_SNAPSHOT_SCHEMA_VERSION + 1
        ));
    }

    #[test]
    fn preview_snapshot_rejects_invalid_scene_motion_path() {
        let mut snapshot = preview_snapshot(&default_preview_scene(), 0.0);
        snapshot.scene.sprite.path.seconds_per_loop = 0.0;

        assert!(matches!(
            snapshot.validate(),
            Err(PreviewSnapshotValidationError::InvalidScene(
                PreviewSceneValidationError::InvalidMotionPath
            ))
        ));
    }

    #[test]
    fn preview_snapshot_defaults_missing_lighting_for_legacy_transfer() {
        let mut value = serde_json::to_value(preview_snapshot(&default_preview_scene(), 0.0))
            .expect("snapshot should serialize");
        value
            .as_object_mut()
            .expect("snapshot should be an object")
            .remove("lighting");

        let loaded: PreviewSnapshot =
            serde_json::from_value(value).expect("legacy snapshot should deserialize");

        assert_eq!(loaded.lighting, PreviewLighting::default());
        loaded
            .validate()
            .expect("legacy snapshot should validate with default lighting");
    }

    #[test]
    fn preview_lighting_validates_point_cone_occluders_and_probes() {
        let lighting = sample_preview_lighting();

        lighting
            .validate()
            .expect("sample lighting should validate");
        assert_eq!(lighting.enabled_light_count(), 2);
        assert!(lighting
            .lights
            .iter()
            .any(|light| light.kind == PreviewLightKind::Cone));
    }

    #[test]
    fn preview_lighting_overlay_batch_draws_lights_occluders_and_probes() {
        let lighting = sample_preview_lighting();
        let batch = preview_lighting_overlay_batch(&lighting);

        batch
            .validate()
            .expect("lighting overlay batch should validate");
        assert_eq!(batch.id, "preview.lighting-overlay");
        assert_eq!(batch.instances.len(), 13);
        assert!(batch
            .instances
            .iter()
            .any(|instance| instance.id == "preview.light.light.street-lamp.point-ring-0"));
        assert!(batch
            .instances
            .iter()
            .any(|instance| instance.id == "preview.light.light.player-flashlight.cone-segment-4"));
        assert!(batch
            .instances
            .iter()
            .any(|instance| instance.id == "preview.light-occluder.occluder.stone-wall"));

        let sorted = batch.sorted_instances();
        assert!(sorted
            .first()
            .expect("first light")
            .id
            .contains("preview.light."));
        assert!(sorted
            .last()
            .expect("last probe")
            .id
            .contains("preview.light-probe."));

        let cone_start = batch
            .instances
            .iter()
            .find(|instance| instance.id.ends_with("cone-segment-0"))
            .expect("first cone segment");
        let cone_end = batch
            .instances
            .iter()
            .find(|instance| instance.id.ends_with("cone-segment-4"))
            .expect("last cone segment");

        assert!(cone_end.position[0] > cone_start.position[0]);
        assert!(cone_end.size[1] > cone_start.size[1]);
    }

    #[test]
    fn preview_gpu_light_mask_batch_packs_enabled_point_and_cone_lights() {
        let lighting = sample_preview_lighting();
        let camera = preview_camera(&default_preview_scene());
        let batch = preview_gpu_light_mask_batch(&lighting, &camera);

        assert_eq!(batch.ambient_color, lighting.ambient_color);
        assert_eq!(batch.ambient_intensity, lighting.ambient_intensity);
        assert_eq!(batch.lights.len(), 2);
        assert_eq!(batch.occluders.len(), 2);
        assert_eq!(batch.probe_diagnostics.len(), 2);

        let point = batch
            .lights
            .iter()
            .find(|light| light.id == "light.street-lamp")
            .expect("point light should pack");
        assert_eq!(point.kind, PreviewGpuLightMaskKind::Point);
        assert_eq!(point.falloff, PreviewLightFalloff::Smooth);
        assert_eq!(point.color, [1.0, 0.82, 0.55]);
        assert!(point.quad_scale_clip[0] > 0.0);
        assert!(point.quad_scale_clip[1] > 0.0);
        assert_near(point.cone_half_angle_cos, -1.0);
        assert_eq!(point.center_world, [0.34, 0.24]);
        assert_near(point.radius_world, 0.54);

        let cone = batch
            .lights
            .iter()
            .find(|light| light.id == "light.player-flashlight")
            .expect("cone light should pack");
        assert_eq!(cone.kind, PreviewGpuLightMaskKind::Cone);
        assert_eq!(cone.direction_unit, [1.0, 0.0]);
        assert!(cone.cone_half_angle_cos > 0.9);
        assert!(cone.intensity > point.intensity);

        let rect = batch
            .occluders
            .iter()
            .find(|occluder| occluder.id == "occluder.stone-wall")
            .expect("rect occluder should pack");
        assert_eq!(rect.kind, PreviewGpuLightOccluderKind::Rect);
        assert_near(rect.opacity, 0.8);
    }

    #[test]
    fn preview_gpu_light_mask_batch_skips_disabled_lights() {
        let mut lighting = sample_preview_lighting();
        lighting.lights[0].enabled = false;
        let camera = preview_camera(&default_preview_scene());
        let batch = preview_gpu_light_mask_batch(&lighting, &camera);

        assert_eq!(batch.lights.len(), 1);
        assert_eq!(batch.lights[0].id, "light.player-flashlight");
    }

    #[test]
    fn preview_light_level_at_applies_rect_occluder_multiplier() {
        let mut lighting = PreviewLighting {
            ambient_color: [1.0, 1.0, 1.0],
            ambient_intensity: 0.0,
            lights: vec![PreviewLight::point(
                "light.test",
                [0.0, 0.0, 0.0],
                [1.0, 1.0, 1.0],
                1.0,
                2.0,
                PreviewLightFalloff::Linear,
            )],
            occluders: vec![PreviewLightOccluder {
                id: "occluder.wall".to_string(),
                shape: PreviewLightOccluderShape::Rect {
                    center: [0.5, 0.0, 0.0],
                    width: 0.1,
                    height: 1.0,
                },
                opacity: 0.8,
            }],
            probes: Vec::new(),
        };

        let blocked = preview_light_level_at(&lighting, [1.0, 0.0, 0.0]);
        lighting.occluders.clear();
        let unblocked = preview_light_level_at(&lighting, [1.0, 0.0, 0.0]);

        assert!(blocked.direct_level < unblocked.direct_level);
        assert!(blocked.contributions[0].occluded);
        assert_near(blocked.contributions[0].occlusion_multiplier, 0.2);
    }

    #[test]
    fn preview_light_level_at_applies_circle_occluder_multiplier() {
        let lighting = PreviewLighting {
            ambient_color: [1.0, 1.0, 1.0],
            ambient_intensity: 0.0,
            lights: vec![PreviewLight::point(
                "light.test",
                [0.0, 0.0, 0.0],
                [1.0, 1.0, 1.0],
                1.0,
                2.0,
                PreviewLightFalloff::Linear,
            )],
            occluders: vec![PreviewLightOccluder {
                id: "occluder.column".to_string(),
                shape: PreviewLightOccluderShape::Circle {
                    center: [0.5, 0.0, 0.0],
                    radius: 0.1,
                },
                opacity: 0.5,
            }],
            probes: Vec::new(),
        };

        let sample = preview_light_level_at(&lighting, [1.0, 0.0, 0.0]);

        assert!(sample.contributions[0].occluded);
        assert_near(sample.contributions[0].occlusion_multiplier, 0.5);
        assert_near(sample.direct_level, 0.25);
    }

    #[test]
    fn preview_gpu_light_mask_batch_reports_probe_mismatch_diagnostics() {
        let mut lighting = sample_preview_lighting();
        lighting.probes = vec![PreviewLightProbe {
            id: "probe.unblocked-expectation".to_string(),
            position: [0.9, 0.0, 0.0],
            ambient_level: 0.0,
            direct_level: 0.55,
            total_level: 0.55,
        }];
        lighting.ambient_intensity = 0.0;
        lighting.lights = vec![PreviewLight::point(
            "light.test",
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            1.0,
            2.0,
            PreviewLightFalloff::Linear,
        )];
        lighting.occluders = vec![PreviewLightOccluder {
            id: "occluder.wall".to_string(),
            shape: PreviewLightOccluderShape::Rect {
                center: [0.5, 0.0, 0.0],
                width: 0.1,
                height: 1.0,
            },
            opacity: 0.8,
        }];
        let camera = preview_camera(&default_preview_scene());

        let batch = preview_gpu_light_mask_batch(&lighting, &camera);
        let diagnostic = batch
            .probe_diagnostics
            .first()
            .expect("probe diagnostic should be reported");

        assert!(diagnostic.direct_delta > 0.4);
        assert!(diagnostic.renderer_direct_level < diagnostic.expected_direct_level);
    }

    #[test]
    fn preview_snapshot_rejects_invalid_lighting() {
        let mut snapshot = preview_snapshot(&default_preview_scene(), 0.0);
        snapshot.lighting.lights[1].cone_angle_degrees = Some(0.0);

        assert!(matches!(
            snapshot.validate(),
            Err(PreviewSnapshotValidationError::InvalidLighting(
                PreviewLightingValidationError::InvalidLightConeAngle { id }
            )) if id == "light.player-flashlight"
        ));
    }

    #[test]
    fn camera_maps_screen_delta_to_world_delta() {
        let camera = Camera2d {
            position: [0.0, 0.0],
            viewport_size: [10.0, 5.0],
            zoom: 1.0,
        };

        assert_eq!(
            camera.screen_delta_to_world_delta([100.0, 50.0], [1000.0, 500.0]),
            [1.0, -0.5]
        );
        assert_eq!(
            camera.screen_to_world([500.0, 250.0], [1000.0, 500.0]),
            [0.0, 0.0]
        );
    }

    #[test]
    fn camera_zoom_affects_screen_delta_to_world_delta() {
        let camera = Camera2d {
            position: [0.0, 0.0],
            viewport_size: [10.0, 5.0],
            zoom: 2.0,
        };

        assert_eq!(
            camera.screen_delta_to_world_delta([100.0, 50.0], [1000.0, 500.0]),
            [0.5, -0.25]
        );
    }

    #[test]
    fn preview_sprite_batch_validates_and_sorts() {
        let scene = default_preview_scene();
        let batch = preview_sprite_batch(&scene, 0.0);
        let sorted = batch.sorted_instances();

        batch.validate().expect("preview batch should validate");
        assert_eq!(
            batch.instances.len(),
            scene.grid.columns as usize * scene.grid.rows as usize + 1
        );
        assert_eq!(sorted.first().expect("first instance").layer, 0);
        assert_eq!(
            sorted.last().expect("last instance").id,
            "preview.sprite.hero"
        );
    }

    #[test]
    fn sprite_batch_serializes_for_editor_or_runtime_transfer() {
        let json = serde_json::to_string(&preview_sprite_batch(&default_preview_scene(), 0.0))
            .expect("batch should serialize");

        assert!(json.contains("schemaVersion"));
        assert!(json.contains("atlasId"));
        assert!(json.contains("flipX"));
        assert!(json.contains("rotationRadians"));
    }

    #[test]
    fn preview_editor_overlay_batch_validates() {
        let scene = default_preview_scene();
        let batch = preview_editor_overlay_batch(&scene, 0.0);

        batch.validate().expect("overlay batch should validate");
        assert_eq!(batch.id, "preview.editor-overlay");
        assert!(batch
            .instances
            .iter()
            .any(|instance| instance.id == "preview.overlay.origin.horizontal"));
        assert!(batch
            .instances
            .iter()
            .all(|instance| instance.source.sprite_id == "overlay.selection"));
        assert!(batch
            .instances
            .iter()
            .all(|instance| instance.source.atlas_id == "preview.overlay"));
    }

    #[test]
    fn overlay_mesh_batch_validates_and_serializes_for_editor_transfer() {
        let batch = sample_overlay_mesh_batch();

        batch.validate().expect("mesh batch should validate");
        assert_eq!(batch.indices, vec![0, 1, 2]);
        assert_eq!(batch.vertices[0].source_primitive_id, "guide.arrow");
        assert_eq!(batch.vertices[0].layer, 42);
        assert_eq!(batch.vertices[0].source_order, 7);

        let json = serde_json::to_string(&batch).expect("mesh batch should serialize");

        assert!(json.contains("sourcePrimitiveId"));
        assert!(json.contains("antialiasFringe"));
    }

    #[test]
    fn overlay_mesh_batch_rejects_invalid_index_bounds() {
        let mut batch = sample_overlay_mesh_batch();
        batch.indices[2] = 12;

        let result = batch.validate();

        assert!(matches!(
            result,
            Err(OverlayMeshValidationError::InvalidIndex {
                index_position: 2,
                index_value: 12,
                vertex_count: 3
            })
        ));
    }

    #[test]
    fn overlay_mesh_batch_rejects_unknown_vertex_source_primitive() {
        let mut batch = sample_overlay_mesh_batch();
        batch.vertices[1].source_primitive_id = "guide.missing".to_string();

        let result = batch.validate();

        assert!(matches!(
            result,
            Err(OverlayMeshValidationError::UnknownVertexSourcePrimitiveId {
                vertex_index: 1,
                source_primitive_id
            }) if source_primitive_id == "guide.missing"
        ));
    }

    #[test]
    fn overlay_mesh_batch_rejects_invalid_vertex_and_source_metadata() {
        let mut invalid_color = sample_overlay_mesh_batch();
        invalid_color.vertices[0].color[3] = 1.5;
        assert!(matches!(
            invalid_color.validate(),
            Err(OverlayMeshValidationError::InvalidVertexColor { vertex_index: 0 })
        ));

        let mut invalid_bounds = sample_overlay_mesh_batch();
        invalid_bounds.source_primitives[0].bounds.min = [2.0, 0.0];
        invalid_bounds.source_primitives[0].bounds.max = [1.0, 1.0];
        assert!(matches!(
            invalid_bounds.validate(),
            Err(OverlayMeshValidationError::InvalidSourcePrimitiveBounds { id })
                if id == "guide.arrow"
        ));
    }

    #[test]
    fn overlay_polyline_stroke_tessellates_square_caps_deterministically() {
        let request = OverlayStrokeTessellationRequest {
            points: vec![[0.0, 0.0], [2.0, 0.0]],
            cap: OverlayStrokeCap::Square,
            ..sample_stroke_tessellation_request()
        };

        let mesh = tessellate_overlay_polyline_stroke(&request).expect("stroke should tessellate");

        mesh.validate().expect("mesh should validate");
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.indices, vec![0, 1, 2, 0, 2, 3]);
        assert_eq!(mesh.source_primitives[0].bounds.min, [-0.25, -0.25]);
        assert_eq!(mesh.source_primitives[0].bounds.max, [2.25, 0.25]);
        assert!(mesh
            .vertices
            .iter()
            .all(|vertex| vertex.source_primitive_id == "stroke.path"));
    }

    #[test]
    fn overlay_polyline_stroke_represents_joins_and_arrowheads() {
        let request = OverlayStrokeTessellationRequest {
            points: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]],
            join: OverlayStrokeJoin::Bevel,
            arrowheads: OverlayStrokeArrowheads {
                start: None,
                end: Some(OverlayArrowhead {
                    length: 0.35,
                    width: 0.5,
                }),
            },
            ..sample_stroke_tessellation_request()
        };

        let mesh = tessellate_overlay_polyline_stroke(&request).expect("stroke should tessellate");

        assert!(
            mesh.vertices.len() > 8,
            "join and arrowhead should add geometry"
        );
        assert!(
            mesh.indices.len() > 12,
            "join and arrowhead should add triangles"
        );
        assert_eq!(mesh.source_primitives[0].id, "stroke.path");
        assert_eq!(mesh.source_primitives[0].source_order, 3);
    }

    #[test]
    fn overlay_polyline_stroke_rejects_degenerate_segments() {
        let request = OverlayStrokeTessellationRequest {
            points: vec![[0.0, 0.0], [0.0, 0.0]],
            ..sample_stroke_tessellation_request()
        };

        let result = tessellate_overlay_polyline_stroke(&request);

        assert!(matches!(
            result,
            Err(OverlayTessellationError::DegenerateSegment { segment_index: 0 })
        ));
    }

    #[test]
    fn overlay_convex_polygon_fill_tessellates_triangle_fan() {
        let request = OverlayFillTessellationRequest {
            batch_id: "mesh.fill".to_string(),
            primitive_id: "fill.panel".to_string(),
            points: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]],
            color: [0.8, 0.2, 0.4, 0.75],
            layer: 12,
            depth: 0.4,
            source_order: 4,
        };

        let mesh =
            tessellate_overlay_convex_polygon_fill(&request).expect("fill should tessellate");

        mesh.validate().expect("mesh should validate");
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.indices, vec![0, 1, 2, 0, 2, 3]);
        assert_eq!(mesh.source_primitives[0].bounds.min, [0.0, 0.0]);
        assert_eq!(mesh.source_primitives[0].bounds.max, [2.0, 1.0]);
    }

    #[test]
    fn overlay_convex_polygon_fill_rejects_degenerate_polygon() {
        let request = OverlayFillTessellationRequest {
            batch_id: "mesh.fill".to_string(),
            primitive_id: "fill.line".to_string(),
            points: vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]],
            color: [0.8, 0.2, 0.4, 0.75],
            layer: 12,
            depth: 0.4,
            source_order: 4,
        };

        let result = tessellate_overlay_convex_polygon_fill(&request);

        assert!(matches!(
            result,
            Err(OverlayTessellationError::DegeneratePolygon)
        ));
    }

    #[test]
    fn overlay_primitives_convert_to_sprite_instances() {
        let batch = OverlayPrimitiveBatch {
            id: "test.overlay".to_string(),
            primitives: vec![
                OverlayPrimitive {
                    id: "test.selection".to_string(),
                    shape: OverlayPrimitiveShape::RectOutline {
                        center: [2.0, 3.0],
                        size: [4.0, 2.0],
                        thickness: 0.1,
                    },
                    style: test_overlay_style(10, 0.5),
                },
                OverlayPrimitive {
                    id: "test.crosshair".to_string(),
                    shape: OverlayPrimitiveShape::Crosshair {
                        center: [0.0, 0.0],
                        size: 1.0,
                        thickness: 0.05,
                    },
                    style: test_overlay_style(11, 0.0),
                },
            ],
        };

        let sprite_batch = batch.to_sprite_batch().expect("primitives should convert");

        sprite_batch
            .validate()
            .expect("converted overlay batch should validate");
        assert_eq!(sprite_batch.instances.len(), 6);
        assert!(sprite_batch
            .instances
            .iter()
            .any(|instance| instance.id == "test.selection.top"));
        assert!(sprite_batch
            .instances
            .iter()
            .any(|instance| instance.id == "test.crosshair.vertical"));
        assert!(sprite_batch
            .instances
            .iter()
            .all(|instance| instance.source.atlas_id == PREVIEW_OVERLAY_ATLAS_ID));
    }

    #[test]
    fn overlay_filled_quad_and_axis_aligned_line_convert() {
        let batch = OverlayPrimitiveBatch {
            id: "test.overlay".to_string(),
            primitives: vec![
                OverlayPrimitive {
                    id: "test.quad".to_string(),
                    shape: OverlayPrimitiveShape::FilledQuad {
                        center: [1.0, 1.0],
                        size: [2.0, 3.0],
                    },
                    style: test_overlay_style(8, 0.0),
                },
                OverlayPrimitive {
                    id: "test.line".to_string(),
                    shape: OverlayPrimitiveShape::Line {
                        start: [-1.0, 2.0],
                        end: [3.0, 2.0],
                        thickness: 0.2,
                    },
                    style: test_overlay_style(9, 0.0),
                },
            ],
        };

        let sprite_batch = batch.to_sprite_batch().expect("line should convert");

        assert_eq!(sprite_batch.instances.len(), 2);
        assert_eq!(sprite_batch.instances[1].position, [1.0, 2.0]);
        assert_eq!(sprite_batch.instances[1].size, [4.0, 0.2]);
        assert_eq!(sprite_batch.instances[1].rotation_radians, 0.0);
    }

    #[test]
    fn overlay_vertical_line_converts_to_rotated_quad() {
        let batch = OverlayPrimitiveBatch {
            id: "test.overlay".to_string(),
            primitives: vec![OverlayPrimitive {
                id: "test.vertical".to_string(),
                shape: OverlayPrimitiveShape::Line {
                    start: [2.0, -1.0],
                    end: [2.0, 3.0],
                    thickness: 0.2,
                },
                style: test_overlay_style(9, 0.0),
            }],
        };

        let sprite_batch = batch
            .to_sprite_batch()
            .expect("vertical line should convert");
        let instance = sprite_batch
            .instances
            .first()
            .expect("vertical line instance");

        assert_eq!(instance.position, [2.0, 1.0]);
        assert_eq!(instance.size, [4.0, 0.2]);
        assert!((instance.rotation_radians - std::f32::consts::FRAC_PI_2).abs() < 0.0001);
    }

    #[test]
    fn overlay_primitives_convert_diagonal_lines_to_rotated_quads() {
        let batch = OverlayPrimitiveBatch {
            id: "test.overlay".to_string(),
            primitives: vec![OverlayPrimitive {
                id: "test.diagonal".to_string(),
                shape: OverlayPrimitiveShape::Line {
                    start: [0.0, 0.0],
                    end: [1.0, 1.0],
                    thickness: 0.1,
                },
                style: test_overlay_style(9, 0.0),
            }],
        };

        let sprite_batch = batch
            .to_sprite_batch()
            .expect("diagonal line should convert");
        let instance = sprite_batch
            .instances
            .first()
            .expect("diagonal line instance");

        assert_eq!(instance.position, [0.5, 0.5]);
        assert!((instance.size[0] - std::f32::consts::SQRT_2).abs() < 0.0001);
        assert_eq!(instance.size[1], 0.1);
        assert!((instance.rotation_radians - std::f32::consts::FRAC_PI_4).abs() < 0.0001);
    }

    #[test]
    fn overlay_primitives_reject_zero_length_lines() {
        let batch = OverlayPrimitiveBatch {
            id: "test.overlay".to_string(),
            primitives: vec![OverlayPrimitive {
                id: "test.zero-length".to_string(),
                shape: OverlayPrimitiveShape::Line {
                    start: [1.0, 1.0],
                    end: [1.0, 1.0],
                    thickness: 0.1,
                },
                style: test_overlay_style(9, 0.0),
            }],
        };

        assert!(matches!(
            batch.to_sprite_batch(),
            Err(OverlayPrimitiveValidationError::InvalidSize { id })
                if id == "test.zero-length"
        ));
    }

    #[test]
    fn overlay_primitive_batch_serializes_for_editor_transfer() {
        let batch = OverlayPrimitiveBatch {
            id: "test.overlay".to_string(),
            primitives: vec![OverlayPrimitive {
                id: "test.quad".to_string(),
                shape: OverlayPrimitiveShape::FilledQuad {
                    center: [1.0, 1.0],
                    size: [2.0, 3.0],
                },
                style: test_overlay_style(8, 0.0),
            }],
        };

        let json = serde_json::to_string(&batch).expect("overlay primitive batch should serialize");

        assert!(json.contains("filledQuad"));
        assert!(json.contains("color"));
        assert!(json.contains("layer"));
    }

    #[test]
    fn overlay_text_label_batch_converts_to_glyph_sprite_instances() {
        let batch = OverlayTextLabelBatch {
            id: "test.text".to_string(),
            labels: vec![OverlayTextLabel {
                id: "label.hero".to_string(),
                text: "Hero 10".to_string(),
                anchor: OverlayTextAnchor::Screen {
                    position: [100.0, 80.0],
                },
                color: [0.9, 1.0, 0.65, 1.0],
                layer: 42,
                depth: 0.25,
                scale: OverlayTextScale::Screen {
                    glyph_height_pixels: 14.0,
                },
            }],
        };
        let context = OverlayTextLayoutContext {
            camera: Camera2d {
                position: [0.0, 0.0],
                viewport_size: [10.0, 5.0],
                zoom: 1.0,
            },
            surface_size: [1000.0, 500.0],
        };

        let sprite_batch = batch
            .to_sprite_batch(context)
            .expect("text labels should convert");

        sprite_batch
            .validate()
            .expect("text sprite batch should validate");
        assert_eq!(sprite_batch.id, "test.text");
        assert_eq!(sprite_batch.instances.len(), 6);
        assert!(sprite_batch
            .instances
            .iter()
            .all(|instance| instance.source.atlas_id == PREVIEW_TEXT_ATLAS_ID));
        assert_eq!(sprite_batch.instances[0].source.sprite_id, "glyph.H");
        assert_eq!(sprite_batch.instances[1].source.sprite_id, "glyph.E");
        assert_eq!(sprite_batch.instances[2].source.sprite_id, "glyph.R");
        assert_eq!(sprite_batch.instances[3].source.sprite_id, "glyph.O");
        assert!(sprite_batch.instances[1].position[0] > sprite_batch.instances[0].position[0]);
        assert!((sprite_batch.instances[0].size[1] - 0.14).abs() < 0.0001);
    }

    #[test]
    fn overlay_text_label_batch_converts_to_sdf_metrics() {
        let batch = OverlayTextLabelBatch {
            id: "test.text".to_string(),
            labels: vec![OverlayTextLabel {
                id: "label.hero".to_string(),
                text: "Hero 10".to_string(),
                anchor: OverlayTextAnchor::Screen {
                    position: [320.0, 180.0],
                },
                color: [0.9, 0.95, 1.0, 1.0],
                layer: 42,
                depth: 0.25,
                scale: OverlayTextScale::Screen {
                    glyph_height_pixels: 14.0,
                },
            }],
        };
        let context = OverlayTextLayoutContext {
            camera: Camera2d {
                position: [0.0, 0.0],
                viewport_size: [4.0, 3.0],
                zoom: 1.0,
            },
            surface_size: [640.0, 480.0],
        };

        let sdf_batch = batch
            .to_sdf_text_batch(context)
            .expect("text labels should convert to SDF metrics");

        assert_eq!(sdf_batch.id, "test.text");
        assert_eq!(sdf_batch.atlas_id, PREVIEW_SDF_TEXT_ATLAS_ID);
        assert_eq!(sdf_batch.glyphs.len(), 6);
        assert!(sdf_batch
            .glyphs
            .iter()
            .all(|glyph| glyph.source.atlas_id == PREVIEW_SDF_TEXT_ATLAS_ID));
        assert_eq!(sdf_batch.glyphs[0].source.sprite_id, "sdf.glyph.H");
        assert_eq!(sdf_batch.glyphs[1].source.sprite_id, "sdf.glyph.E");
        assert!(sdf_batch.glyphs[0].spread_world > 0.0);
    }

    #[test]
    fn overlay_text_rejects_invalid_labels() {
        let unsupported = OverlayTextLabelBatch {
            id: "test.text".to_string(),
            labels: vec![OverlayTextLabel {
                id: "label.bad".to_string(),
                text: "HERO~".to_string(),
                anchor: OverlayTextAnchor::World {
                    position: [0.0, 0.0],
                },
                color: [1.0, 1.0, 1.0, 1.0],
                layer: 1,
                depth: 0.0,
                scale: OverlayTextScale::World { glyph_height: 0.1 },
            }],
        };

        assert!(matches!(
            unsupported.validate(),
            Err(OverlayTextValidationError::UnsupportedCharacter { id, .. })
                if id == "label.bad"
        ));

        let too_long = OverlayTextLabelBatch {
            id: "test.text".to_string(),
            labels: vec![OverlayTextLabel {
                id: "label.long".to_string(),
                text: "A".repeat(PREVIEW_TEXT_MAX_CHARS + 1),
                anchor: OverlayTextAnchor::World {
                    position: [0.0, 0.0],
                },
                color: [1.0, 1.0, 1.0, 1.0],
                layer: 1,
                depth: 0.0,
                scale: OverlayTextScale::World { glyph_height: 0.1 },
            }],
        };

        assert!(matches!(
            too_long.validate(),
            Err(OverlayTextValidationError::TextTooLong { id, actual })
                if id == "label.long" && actual == PREVIEW_TEXT_MAX_CHARS + 1
        ));
    }

    #[test]
    fn preview_bitmap_font_atlas_and_pixels_are_deterministic() {
        let atlas = preview_text_texture_atlas();
        let pixels = preview_text_atlas_pixels();

        atlas.validate().expect("text atlas should validate");
        assert_eq!(atlas.id, PREVIEW_TEXT_ATLAS_ID);
        assert!(atlas.sprites.iter().any(|sprite| sprite.id == "glyph.A"));
        assert!(atlas
            .sprites
            .iter()
            .any(|sprite| sprite.id == "glyph.space"));
        assert_eq!(
            pixels.len(),
            atlas.size.width as usize * atlas.size.height as usize * 4
        );
        assert!(pixels
            .chunks_exact(4)
            .any(|pixel| pixel == [255, 255, 255, 255]));
        assert!(pixels.chunks_exact(4).any(|pixel| pixel == [0, 0, 0, 0]));
    }

    #[test]
    fn preview_sdf_font_atlas_and_pixels_are_deterministic() {
        let atlas = preview_sdf_text_texture_atlas();
        let glyphs = preview_sdf_font_glyphs();
        let pixels = preview_sdf_text_atlas_pixels();

        atlas.validate().expect("SDF text atlas should validate");
        assert_eq!(atlas.id, PREVIEW_SDF_TEXT_ATLAS_ID);
        assert_eq!(atlas.sampling.magnify_filter, TextureFilterMode::Linear);
        assert_eq!(glyphs[0].sprite_id, "sdf.glyph.A");
        assert_eq!(glyphs[0].source_rect.width, PREVIEW_SDF_TEXT_GLYPH_SIZE);
        assert_eq!(
            pixels.len(),
            atlas.size.width as usize * atlas.size.height as usize * 4
        );
        assert!(pixels
            .chunks_exact(4)
            .any(|pixel| pixel[3] > 0 && pixel[3] < 255));
    }

    #[test]
    fn move_gizmo_converts_to_overlay_primitives_and_sprite_batch() {
        let gizmo = test_move_gizmo();
        let primitive_batch = gizmo
            .overlay_primitives()
            .expect("move gizmo primitives should build");
        let sprite_batch = primitive_batch
            .to_sprite_batch()
            .expect("move gizmo primitives should convert");

        assert_eq!(primitive_batch.primitives.len(), 5);
        assert!(primitive_batch
            .primitives
            .iter()
            .any(|primitive| primitive.id == "gizmo.hero.axis.x"));
        assert!(sprite_batch
            .instances
            .iter()
            .any(|instance| instance.id == "gizmo.hero.center.horizontal"));
        sprite_batch
            .validate()
            .expect("move gizmo sprite batch should validate");
    }

    #[test]
    fn move_gizmo_drag_updates_world_position_with_axis_lock() {
        let gizmo = test_move_gizmo();
        let camera = Camera2d {
            position: [0.0, 0.0],
            viewport_size: [10.0, 5.0],
            zoom: 1.0,
        };

        let moved = gizmo
            .moved_position(
                &camera,
                MoveGizmoDrag {
                    screen_delta: [100.0, 50.0],
                    surface_size: [1000.0, 500.0],
                    axis: MoveGizmoAxis::Free,
                },
            )
            .expect("free drag should move");
        let x_locked = gizmo
            .moved_position(
                &camera,
                MoveGizmoDrag {
                    screen_delta: [100.0, 50.0],
                    surface_size: [1000.0, 500.0],
                    axis: MoveGizmoAxis::X,
                },
            )
            .expect("x drag should move");

        assert_eq!(moved, [3.0, 2.5]);
        assert_eq!(x_locked, [3.0, 3.0]);
    }

    #[test]
    fn move_gizmo_rejects_invalid_drag_surface_size() {
        let gizmo = test_move_gizmo();
        let camera = preview_camera(&default_preview_scene());

        assert!(matches!(
            gizmo.moved_position(
                &camera,
                MoveGizmoDrag {
                    screen_delta: [10.0, 0.0],
                    surface_size: [0.0, 500.0],
                    axis: MoveGizmoAxis::Free,
                },
            ),
            Err(MoveGizmoValidationError::InvalidSurfaceSize)
        ));
    }

    #[test]
    fn rotate_scale_gizmo_converts_to_overlay_primitives() {
        let gizmo = test_rotate_scale_gizmo();
        let primitive_batch = gizmo
            .overlay_primitives()
            .expect("rotate/scale gizmo primitives should build");
        let sprite_batch = primitive_batch
            .to_sprite_batch()
            .expect("rotate/scale gizmo primitives should convert");

        assert_eq!(primitive_batch.primitives.len(), 7);
        assert!(primitive_batch
            .primitives
            .iter()
            .any(|primitive| primitive.id == "gizmo.hero.scale.north-east"));
        assert!(primitive_batch
            .primitives
            .iter()
            .any(|primitive| primitive.id == "gizmo.hero.rotate.handle"));
        sprite_batch
            .validate()
            .expect("rotate/scale gizmo sprite batch should validate");
    }

    #[test]
    fn scale_gizmo_drag_updates_size_with_camera_math() {
        let gizmo = test_rotate_scale_gizmo();
        let camera = Camera2d {
            position: [0.0, 0.0],
            viewport_size: [10.0, 10.0],
            zoom: 1.0,
        };

        let scaled = gizmo
            .scaled_size(
                &camera,
                ScaleGizmoDrag {
                    screen_delta: [100.0, -50.0],
                    surface_size: [1000.0, 1000.0],
                    handle: ScaleGizmoHandle::NorthEast,
                },
            )
            .expect("scale drag should produce a size");

        assert_near(scaled[0], 4.0);
        assert_near(scaled[1], 3.0);
    }

    #[test]
    fn rotate_gizmo_drag_returns_angle_delta() {
        let gizmo = test_rotate_scale_gizmo();
        let camera = Camera2d {
            position: [0.0, 0.0],
            viewport_size: [10.0, 10.0],
            zoom: 1.0,
        };

        let delta = gizmo
            .rotation_delta_radians(
                &camera,
                RotateGizmoDrag {
                    start_screen: [600.0, 500.0],
                    current_screen: [500.0, 400.0],
                    surface_size: [1000.0, 1000.0],
                },
            )
            .expect("rotation drag should produce an angle");

        assert!((delta - std::f32::consts::FRAC_PI_2).abs() < 0.0001);
    }

    #[test]
    fn rotate_scale_gizmo_rejects_invalid_bounds() {
        let mut gizmo = test_rotate_scale_gizmo();
        gizmo.size = [0.0, 2.0];

        assert!(matches!(
            gizmo.overlay_primitives(),
            Err(RotateScaleGizmoValidationError::InvalidSize)
        ));
    }

    #[test]
    fn transform_gizmo_ux_prioritizes_active_over_hover_state() {
        let state = TransformGizmoUxState {
            hovered_handle: Some(TransformGizmoHandle::Rotate),
            active_handle: Some(TransformGizmoHandle::ScaleNorthEast),
            ..TransformGizmoUxState::idle("selection.hero")
        };

        assert_eq!(
            state
                .handle_visual_state(TransformGizmoHandle::ScaleNorthEast)
                .expect("active handle should validate"),
            TransformGizmoHandleVisualState::Active
        );
        assert_eq!(
            state
                .handle_visual_state(TransformGizmoHandle::Rotate)
                .expect("hovered handle should validate"),
            TransformGizmoHandleVisualState::Hovered
        );
        assert_eq!(
            state
                .handle_visual_state(TransformGizmoHandle::MoveFree)
                .expect("resting handle should validate"),
            TransformGizmoHandleVisualState::Resting
        );
    }

    #[test]
    fn transform_gizmo_ux_status_mentions_snapping_and_axis_lock() {
        let state = TransformGizmoUxState {
            active_handle: Some(TransformGizmoHandle::MoveX),
            snapping: TransformGizmoSnapState::grid_and_angle(0.5, 15.0),
            keyboard_modifiers: TransformGizmoKeyboardModifiers {
                snap: true,
                axis_lock: Some(MoveGizmoAxis::X),
            },
            ..TransformGizmoUxState::idle("selection.hero")
        };

        let message = state.status_message().expect("status should validate");

        assert!(message.contains("Dragging move X axis"));
        assert!(message.contains("Snapping grid 0.50, angle 15.0 deg."));
        assert!(message.contains("Axis lock X."));
    }

    #[test]
    fn transform_gizmo_ux_error_disables_handles_and_surfaces_status() {
        let state = TransformGizmoUxState {
            hovered_handle: Some(TransformGizmoHandle::MoveFree),
            error_message: Some("Selection has no editable transform.".to_string()),
            ..TransformGizmoUxState::idle("selection.hero")
        };

        assert_eq!(
            state
                .handle_visual_state(TransformGizmoHandle::MoveFree)
                .expect("error state should validate"),
            TransformGizmoHandleVisualState::Disabled
        );
        assert_eq!(
            state.status_message().expect("status should validate"),
            "Transform gizmo error: Selection has no editable transform."
        );
    }

    #[test]
    fn transform_gizmo_ux_rejects_invalid_snap_settings_when_modifier_requests_snap() {
        let state = TransformGizmoUxState {
            snapping: TransformGizmoSnapState {
                enabled: false,
                grid_size: 0.0,
                angle_degrees: 15.0,
            },
            keyboard_modifiers: TransformGizmoKeyboardModifiers {
                snap: true,
                axis_lock: None,
            },
            ..TransformGizmoUxState::idle("selection.hero")
        };

        assert!(matches!(
            state.validate(),
            Err(TransformGizmoUxValidationError::InvalidSnapGridSize)
        ));
    }

    #[test]
    fn transform_gizmo_pointer_hover_sets_hovered_handle() {
        let (move_gizmo, rotate_scale_gizmo) = test_pointer_gizmos();
        let camera = test_pointer_camera();
        let input = test_pointer_input(TransformGizmoPointerPhase::Hover, [2.8, 3.0], &camera);

        let update = TransformGizmoUxState::idle("selection.hero")
            .apply_pointer_event(&move_gizmo, &rotate_scale_gizmo, &camera, input)
            .expect("hover should update transform state");

        assert_eq!(update.hit.handle, Some(TransformGizmoHandle::MoveX));
        assert_eq!(
            update.state.hovered_handle,
            Some(TransformGizmoHandle::MoveX)
        );
        assert!(update.status_message.contains("Ready to drag move X axis"));
    }

    #[test]
    fn transform_gizmo_pointer_drag_flow_sets_and_clears_active_handle() {
        let (move_gizmo, rotate_scale_gizmo) = test_pointer_gizmos();
        let camera = test_pointer_camera();
        let down = test_pointer_input(TransformGizmoPointerPhase::PointerDown, [2.0, 3.0], &camera);
        let drag = test_pointer_input(TransformGizmoPointerPhase::Drag, [2.4, 3.0], &camera);
        let up = test_pointer_input(TransformGizmoPointerPhase::PointerUp, [2.4, 3.0], &camera);

        let down_update = TransformGizmoUxState::idle("selection.hero")
            .apply_pointer_event(&move_gizmo, &rotate_scale_gizmo, &camera, down)
            .expect("pointer down should activate a handle");
        let drag_update = down_update
            .state
            .apply_pointer_event(&move_gizmo, &rotate_scale_gizmo, &camera, drag)
            .expect("drag should keep active handle");
        let up_update = drag_update
            .state
            .apply_pointer_event(&move_gizmo, &rotate_scale_gizmo, &camera, up)
            .expect("pointer up should clear active handle");

        assert_eq!(
            down_update.state.active_handle,
            Some(TransformGizmoHandle::MoveFree)
        );
        assert_eq!(
            drag_update.state.active_handle,
            Some(TransformGizmoHandle::MoveFree)
        );
        assert_eq!(up_update.state.active_handle, None);
    }

    #[test]
    fn transform_gizmo_pointer_cancel_clears_active_handle_and_reports_status() {
        let (move_gizmo, rotate_scale_gizmo) = test_pointer_gizmos();
        let camera = test_pointer_camera();
        let state = TransformGizmoUxState {
            active_handle: Some(TransformGizmoHandle::Rotate),
            hovered_handle: Some(TransformGizmoHandle::Rotate),
            ..TransformGizmoUxState::idle("selection.hero")
        };
        let input = test_pointer_input(TransformGizmoPointerPhase::Cancel, [2.0, 3.0], &camera);

        let update = state
            .apply_pointer_event(&move_gizmo, &rotate_scale_gizmo, &camera, input)
            .expect("cancel should clear transform state");

        assert_eq!(update.state.active_handle, None);
        assert_eq!(update.state.hovered_handle, None);
        assert!(update.status_message.contains("Transform drag cancelled"));
    }

    #[test]
    fn transform_gizmo_pointer_passes_modifier_state_into_ux_state() {
        let (move_gizmo, rotate_scale_gizmo) = test_pointer_gizmos();
        let camera = test_pointer_camera();
        let mut input =
            test_pointer_input(TransformGizmoPointerPhase::PointerDown, [2.8, 3.0], &camera);
        input.snapping = TransformGizmoSnapState::grid_and_angle(0.5, 15.0);
        input.keyboard_modifiers = TransformGizmoKeyboardModifiers {
            snap: true,
            axis_lock: Some(MoveGizmoAxis::X),
        };

        let update = TransformGizmoUxState::idle("selection.hero")
            .apply_pointer_event(&move_gizmo, &rotate_scale_gizmo, &camera, input)
            .expect("modifier state should be accepted");

        assert!(update.state.keyboard_modifiers.snap);
        assert_eq!(
            update.state.keyboard_modifiers.axis_lock,
            Some(MoveGizmoAxis::X)
        );
        assert!(update.status_message.contains("Snapping grid 0.50"));
        assert!(update.status_message.contains("Axis lock X"));
    }

    #[test]
    fn sprite_batch_groups_instances_by_atlas_in_draw_order() {
        let mut batch = SpriteBatch {
            schema_version: SPRITE_BATCH_SCHEMA_VERSION,
            id: "batch.multi-atlas".to_string(),
            instances: vec![
                test_instance("a.low", "atlas.a", 0, 0.0),
                test_instance("b.middle", "atlas.b", 1, 0.0),
                test_instance("a.high", "atlas.a", 2, 0.0),
            ],
        };

        let groups = batch.atlas_groups_in_draw_order();

        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].atlas_id, "atlas.a");
        assert_eq!(groups[1].atlas_id, "atlas.b");
        assert_eq!(groups[2].atlas_id, "atlas.a");
        assert_eq!(groups[2].instances[0].id, "a.high");

        batch.instances[2].layer = 0;
        let grouped = batch.atlas_groups_in_draw_order();

        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].instances.len(), 2);
        assert_eq!(grouped[0].atlas_id, "atlas.a");
    }

    #[test]
    fn sprite_batch_validation_rejects_invalid_size() {
        let mut batch = preview_sprite_batch(&default_preview_scene(), 0.0);
        batch.instances[0].size = [0.0, 1.0];

        assert!(matches!(
            batch.validate(),
            Err(SpriteBatchValidationError::InvalidSize { .. })
        ));
    }

    #[test]
    fn sprite_batch_validation_rejects_invalid_rotation() {
        let mut batch = preview_sprite_batch(&default_preview_scene(), 0.0);
        batch.instances[0].rotation_radians = f32::NAN;

        assert!(matches!(
            batch.validate(),
            Err(SpriteBatchValidationError::InvalidRotation { .. })
        ));
    }

    #[test]
    fn preview_texture_atlas_validates() {
        let atlas = preview_texture_atlas();

        atlas.validate().expect("preview atlas should validate");
        assert_eq!(atlas.size.width, 4);
        assert_eq!(atlas.sampling, TextureSampling::nearest());
        assert!(atlas
            .sprites
            .iter()
            .any(|sprite| sprite.id == "sprite.hero.placeholder"));
    }

    #[test]
    fn preview_texture_atlases_include_scene_and_overlay_handles() {
        let atlases = preview_texture_atlases();

        assert_eq!(atlases.len(), 3);
        assert!(atlases.iter().any(|atlas| atlas.id == "preview.generated"));
        assert!(atlases.iter().any(|atlas| atlas.id == "preview.overlay"));
        assert!(atlases
            .iter()
            .any(|atlas| atlas.id == PREVIEW_TEXT_ATLAS_ID));
        for atlas in atlases {
            atlas.validate().expect("preview atlas should validate");
        }
    }

    #[test]
    fn texture_atlas_serializes_for_asset_pipeline() {
        let json = serde_json::to_string(&preview_texture_atlas())
            .expect("texture atlas should serialize");

        assert!(json.contains("preview.generated"));
        assert!(json.contains("sampling"));
        assert!(json.contains("nearest"));
        assert!(json.contains("sourceRect"));
        assert!(json.contains("sprite.hero.placeholder"));
    }

    #[test]
    fn texture_sampling_defaults_to_nearest_for_older_metadata() {
        let json = r#"{
            "id": "atlas.legacy",
            "size": { "width": 1, "height": 1 },
            "sprites": [
                {
                    "id": "sprite.legacy",
                    "sourceRect": { "x": 0, "y": 0, "width": 1, "height": 1 }
                }
            ]
        }"#;

        let atlas: TextureAtlas =
            serde_json::from_str(json).expect("legacy atlas should deserialize");

        assert_eq!(atlas.sampling, TextureSampling::nearest());
        atlas.validate().expect("legacy atlas should validate");
    }

    #[test]
    fn texture_sampling_can_express_linear_filtering() {
        let sampling = TextureSampling::linear();

        assert_eq!(sampling.magnify_filter, TextureFilterMode::Linear);
        assert_eq!(sampling.minify_filter, TextureFilterMode::Linear);
        assert_eq!(sampling.mipmap_filter, TextureFilterMode::Linear);
    }

    #[test]
    fn texture_atlas_validation_rejects_out_of_bounds_rect() {
        let mut atlas = preview_texture_atlas();
        atlas.sprites[0].source_rect.x = atlas.size.width;

        assert!(matches!(
            atlas.validate(),
            Err(TextureAtlasValidationError::SpriteRectOutOfBounds { .. })
        ));
    }

    fn test_instance(id: &str, atlas_id: &str, layer: i32, depth: f32) -> SpriteInstance {
        SpriteInstance {
            id: id.to_string(),
            source: SpriteSourceRef {
                atlas_id: atlas_id.to_string(),
                sprite_id: "sprite".to_string(),
                source_rect: Some(TextureRect {
                    x: 0,
                    y: 0,
                    width: 1,
                    height: 1,
                }),
            },
            position: [0.0, 0.0],
            size: [1.0, 1.0],
            layer,
            depth,
            tint: [1.0, 1.0, 1.0, 1.0],
            flip_x: false,
            flip_y: false,
            rotation_radians: 0.0,
        }
    }

    fn test_overlay_style(layer: i32, depth: f32) -> OverlayStyle {
        OverlayStyle {
            color: [1.0, 0.8, 0.2, 0.9],
            layer,
            depth,
        }
    }

    fn sample_overlay_mesh_batch() -> OverlayMeshBatch {
        OverlayMeshBatch {
            id: "test.overlay-mesh".to_string(),
            vertices: vec![
                OverlayMeshVertex {
                    position: [0.0, 0.0],
                    color: [0.2, 0.7, 1.0, 0.9],
                    layer: 42,
                    depth: 0.25,
                    source_order: 7,
                    source_primitive_id: "guide.arrow".to_string(),
                    antialias_fringe: Some(OverlayMeshAntialiasFringe {
                        distance: 0.05,
                        coverage: 0.5,
                    }),
                },
                OverlayMeshVertex {
                    position: [1.0, 0.0],
                    color: [0.2, 0.7, 1.0, 0.9],
                    layer: 42,
                    depth: 0.25,
                    source_order: 7,
                    source_primitive_id: "guide.arrow".to_string(),
                    antialias_fringe: None,
                },
                OverlayMeshVertex {
                    position: [0.5, 1.0],
                    color: [0.2, 0.7, 1.0, 0.9],
                    layer: 42,
                    depth: 0.25,
                    source_order: 7,
                    source_primitive_id: "guide.arrow".to_string(),
                    antialias_fringe: None,
                },
            ],
            indices: vec![0, 1, 2],
            source_primitives: vec![OverlayMeshSourcePrimitive {
                id: "guide.arrow".to_string(),
                bounds: OverlayMeshBounds {
                    min: [0.0, 0.0],
                    max: [1.0, 1.0],
                },
                layer: 42,
                depth: 0.25,
                source_order: 7,
            }],
        }
    }

    fn sample_stroke_tessellation_request() -> OverlayStrokeTessellationRequest {
        OverlayStrokeTessellationRequest {
            batch_id: "mesh.stroke".to_string(),
            primitive_id: "stroke.path".to_string(),
            points: vec![[0.0, 0.0], [1.0, 0.0]],
            stroke_width: 0.5,
            color: [0.2, 0.7, 1.0, 0.9],
            layer: 42,
            depth: 0.25,
            source_order: 3,
            cap: OverlayStrokeCap::Butt,
            join: OverlayStrokeJoin::Miter,
            miter_limit: 2.0,
            arrowheads: OverlayStrokeArrowheads {
                start: None,
                end: None,
            },
            flattening_tolerance: 0.05,
        }
    }

    fn test_move_gizmo() -> MoveGizmo {
        MoveGizmo {
            id: "gizmo.hero".to_string(),
            selection_id: "selection.hero".to_string(),
            position: [2.0, 3.0],
            axis_length: 0.8,
            handle_size: 0.14,
        }
    }

    fn test_rotate_scale_gizmo() -> RotateScaleGizmo {
        RotateScaleGizmo {
            id: "gizmo.hero".to_string(),
            selection_id: "selection.hero".to_string(),
            center: [0.0, 0.0],
            size: [2.0, 2.0],
            handle_size: 0.2,
            rotation_handle_offset: 0.8,
        }
    }

    fn test_pointer_gizmos() -> (MoveGizmo, RotateScaleGizmo) {
        (
            MoveGizmo {
                id: "gizmo.hero".to_string(),
                selection_id: "selection.hero".to_string(),
                position: [2.0, 3.0],
                axis_length: 0.8,
                handle_size: 0.14,
            },
            RotateScaleGizmo {
                id: "gizmo.hero".to_string(),
                selection_id: "selection.hero".to_string(),
                center: [2.0, 3.0],
                size: [1.0, 1.0],
                handle_size: 0.18,
                rotation_handle_offset: 0.55,
            },
        )
    }

    fn test_pointer_camera() -> Camera2d {
        Camera2d {
            position: [2.0, 3.0],
            viewport_size: [4.0, 4.0],
            zoom: 1.0,
        }
    }

    fn test_pointer_input(
        phase: TransformGizmoPointerPhase,
        world_position: [f32; 2],
        camera: &Camera2d,
    ) -> TransformGizmoPointerInput {
        let surface_size = [400.0, 400.0];
        let clip = camera.world_to_clip(world_position);

        TransformGizmoPointerInput {
            phase,
            pointer_screen: [
                (clip[0] + 1.0) * 0.5 * surface_size[0],
                (1.0 - clip[1]) * 0.5 * surface_size[1],
            ],
            surface_size,
            snapping: TransformGizmoSnapState::disabled(),
            keyboard_modifiers: TransformGizmoKeyboardModifiers::none(),
        }
    }

    fn assert_near(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 0.0001);
    }
}
