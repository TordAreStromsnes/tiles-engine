# Bitmap Font Overlay Labels MVP

Issue: #105

This slice adds renderer-owned editor text labels without involving React DOM
overlays or exported-game UI text. It follows
[overlay-text-vector-primitives-design.md](overlay-text-vector-primitives-design.md).

## Data Model

`OverlayTextLabelBatch` contains stable `OverlayTextLabel` records:

- `id`
- `text`
- world or screen anchor
- RGBA color
- layer/depth
- world or screen glyph sizing

`OverlayTextLayoutContext` supplies the camera and surface size needed to turn
screen-space anchors or fixed-pixel glyph heights into world-space sprite
instances. Labels convert into a normal `SpriteBatch`, so atlas grouping, layer
sorting, tint, and native preview drawing stay on the existing renderer path.

## Bitmap Atlas

The bundled V0 atlas is `preview.overlay.text`. It contains a deterministic
5x7 bitmap font for printable ASCII labels used by editor diagnostics and debug
overlays. Lowercase input maps to uppercase glyphs. Spaces advance the cursor
but do not emit a sprite instance.

The atlas is generated in code from a glyph metadata table and bitmap rows. This
keeps the fixture small and avoids adding a font-generation dependency before
the renderer has a richer material/text stack.

## Native Preview Use

The native preview now uploads the text atlas beside the scene and overlay
atlases. The editor overlay pass combines primitive overlays with text glyph
instances so the default preview can draw a selection label and origin label.

## V0 Limits

- ASCII-only; no localization, shaping, or non-Latin scripts.
- No kerning, wrapping, rich text, or multiline layout.
- Bitmap glyphs scale crisply at small sizes but are not final UI typography.
- Text is editor-overlay/debug text only, not runtime dialogue or game menus.
- Screen-space sizing depends on camera and surface context at conversion time.

## Follow-Ups

- #217: SDF overlay text for smoother scalable labels. The prototype is
  documented in [sdf-overlay-text-prototype.md](sdf-overlay-text-prototype.md).
- #218: Localization/rich text boundaries for future runtime UI and editor text.
  The decision is documented in
  [text-localization-rich-text-boundaries.md](text-localization-rich-text-boundaries.md).
