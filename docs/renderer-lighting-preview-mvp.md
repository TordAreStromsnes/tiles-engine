# Renderer Lighting Preview MVP

Issue: #192

This slice connects the runtime lighting query shape from
[runtime-lighting-query-mvp.md](runtime-lighting-query-mvp.md) to the native
preview renderer. Issue #214 adds the first GPU-oriented light-mask pass while
keeping the older debug overlay available for diagnostics.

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
into clip-space quads with color, intensity, radius, falloff, direction, and cone
angle metadata. The native preview uploads those instances into a dedicated WGPU
buffer and uses a fragment shader to compute circular point attenuation and cone
attenuation per pixel. Ambient light is represented as a full-screen mask quad.

Set `TILES_PREVIEW_LIGHTING_DEBUG=1` to add the previous CPU debug overlay after
the GPU mask pass. `preview_lighting_overlay_batch` still converts point lights
into concentric tinted quads, cone lights into deterministic beam segments,
occluders into dark overlay quads, and probes into small brightness markers.

## Known Approximation

- Point and cone lights render as shader masks inside instanced bounding quads,
  not as a final HDR/post-process lighting model.
- Occluders remain diagnostic markers only; they do not cast renderer shadows
  yet.
- Probe markers show the runtime query result, but the overlay blend itself does
  not recompute occlusion.

## Deferred GPU Work

The payload is intentionally renderer-facing data rather than editor DOM state.
Deferred work:

- #215: Shadow/occlusion sampling from runtime occluders.
- Blend mode/art-direction controls for final game lighting.
- Editor controls for authoring and debugging lights in-scene.
