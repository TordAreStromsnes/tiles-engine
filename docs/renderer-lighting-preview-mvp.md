# Renderer Lighting Preview MVP

Issue: #192

This slice connects the runtime lighting query shape from
[runtime-lighting-query-mvp.md](runtime-lighting-query-mvp.md) to the native
preview renderer. Issue #214 adds the first GPU-oriented light-mask pass and
issue #215 adds coarse occlusion sampling while keeping the older debug overlay
available for diagnostics.

## Snapshot Payload

`tiles_renderer::PreviewSnapshot` now carries `lighting`:

- `ambientColor` and `ambientIntensity`.
- `lights` with id, point/cone kind, position, direction, cone width, color,
  intensity, radius, falloff, and enabled state.
- `occluders` with `none`, `rect`, or `circle` shapes and opacity.
- `probes` with `ambientLevel`, `directLevel`, and `totalLevel` values copied
  from `RuntimeLightQueryWorld::light_level_at`.

Desktop playtest launch derives this payload from the runtime light query
fixtures so the native preview receives the same lamp, flashlight, falloff, cone,
and coarse occluder metadata used by gameplay queries. The desktop maps runtime
sample coordinates into the compact preview scene bounds in the same spirit as
the current scene-to-preview projection.

## Native Preview Path

The native preview draws three default passes:

1. Scene sprites.
2. GPU light mask.
3. Editor overlays.

`PreviewGpuLightMaskBatch::from_lighting` packs enabled point and cone lights
into clip-space quads with color, intensity, radius, falloff, direction, cone
angle metadata, coarse occluders, and probe comparison diagnostics. The native
preview uploads those light instances into a dedicated WGPU buffer and uploads up
to 64 rect/circle occluders into a uniform block. The fragment shader computes
circular point attenuation, cone attenuation, and the same coarse "segment from
light to target crosses occluder" multiplier described in
[runtime-lighting-query-mvp.md](runtime-lighting-query-mvp.md). Ambient light is
represented as a full-screen mask quad and is not occluded.

Startup logging prints renderer-vs-runtime probe diagnostics. These values make
known approximation mismatches visible while the preview renderer catches up to
runtime gameplay semantics.

Set `TILES_PREVIEW_LIGHTING_DEBUG=1` to add the previous CPU debug overlay after
the GPU mask pass. `preview_lighting_overlay_batch` still converts point lights
into concentric tinted quads, cone lights into deterministic beam segments,
occluders into dark overlay quads, and probes into small brightness markers.

## Known Approximation

- Point and cone lights render as shader masks inside instanced bounding quads,
  not as a final HDR/post-process lighting model.
- Occlusion is sampled per light-mask fragment against a fixed 64-occluder
  budget. Larger scenes need culling or tiled light lists before this should be
  treated as a production renderer path.
- Rect and circle occluders reduce light along a 2D segment test. They do not
  model height, soft penumbra, material scattering, volumetric lighting, or
  physically accurate shadows.
- Probe markers show the runtime query result, and startup diagnostics report the
  renderer approximation delta for each probe.

## Deferred GPU Work

The payload is intentionally renderer-facing data rather than editor DOM state.
Deferred work:

- Blend mode/art-direction controls for final game lighting.
- Culling or tiled budgets for many lights and occluders.
- Physically richer shadowing once map collision, height, or material metadata is
  available.
- Editor controls for authoring and debugging lights in-scene.
