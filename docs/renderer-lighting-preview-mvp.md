# Renderer Lighting Preview MVP

Issue: #192

This slice connects the runtime lighting query shape from
[runtime-lighting-query-mvp.md](runtime-lighting-query-mvp.md) to the native
preview renderer. It is a debug preview path, not the final lighting model.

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

The native preview draws three passes:

1. Scene sprites.
2. Lighting debug overlay.
3. Editor overlays.

`preview_lighting_overlay_batch` converts point lights into concentric tinted
quads, cone lights into deterministic beam segments, occluders into dark overlay
quads, and probes into small brightness markers. This uses the existing
`preview.overlay` atlas so the first path stays simple and inspectable.

## Known Approximation

- Point lights are square overlay glows, not circular masks.
- Cone lights are axis-aligned bounding quads along the beam direction, not
  rotated geometry.
- Occluders are visual markers only; they do not cast renderer shadows yet.
- Probe markers show the runtime query result, but the overlay blend itself does
  not recompute occlusion.

## Deferred GPU Work

The payload is intentionally renderer-facing data rather than editor DOM state,
so it can feed a later GPU light mask or fragment shader pass. Deferred work:

- #214: GPU light-mask pass with circular and cone attenuation.
- #215: Shadow/occlusion sampling from runtime occluders.
- Blend mode/art-direction controls for final game lighting.
- Editor controls for authoring and debugging lights in-scene.
