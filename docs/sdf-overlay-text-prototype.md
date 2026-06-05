# SDF Overlay Text Prototype

Issue: #217

This slice prototypes a renderer-owned signed-distance-field text path for
editor overlay labels. It does not replace the bitmap label renderer from
[bitmap-font-overlay-labels-mvp.md](bitmap-font-overlay-labels-mvp.md); bitmap
labels remain the simple native preview fallback.

## Data Shape

`OverlayTextLabelBatch` now has two conversion paths:

- `to_sprite_batch`: expands labels into bitmap glyph sprite instances using
  `preview.overlay.text`.
- `to_sdf_text_batch`: expands the same labels into `OverlaySdfTextBatch`
  metrics using `preview.overlay.text.sdf`.

The SDF batch records glyph source rectangles, world-space quad position/size,
color, layer/depth, and `spreadWorld`. That keeps SDF rendering as a future
material/shader concern rather than mixing it into the existing sprite contract.

## Atlas Prototype

`preview_sdf_text_texture_atlas` defines deterministic glyph ownership for the
same ASCII debug-label set as the bitmap font. `preview_sdf_text_atlas_pixels`
generates a small SDF-like alpha texture from the existing 5x7 bitmap rows.

This is intentionally a prototype:

- The atlas uses the bitmap source shapes, so it is not final typography.
- Linear sampling is required for useful SDF edges.
- A future native SDF material should sample alpha in linear space and apply
  threshold/smoothing controls in the shader.

## Tradeoffs

SDF labels should scale more smoothly than the 5x7 bitmap path at larger editor
sizes, but they add a dedicated material path and tuning controls. Pixel-art
crispness should remain controllable: small diagnostic labels can continue using
bitmap glyphs, while larger labels can opt into SDF once the shader pass exists.

## Deferred Work

- Native SDF text shader/material pass.
- Runtime dialogue/menu text.
- Localization, shaping, kerning, wrapping, and rich text.
- Crispness controls for pixel-art projects.
