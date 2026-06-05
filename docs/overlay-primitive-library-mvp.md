# Overlay Primitive Library MVP

Overlay primitives are renderer-owned editor drawing data. They let editor tools
describe selection outlines, guides, regions, and markers without hand-building
sprite instances for every feature.

## Primitive Batch

`OverlayPrimitiveBatch` contains:

- Stable batch id.
- Ordered `OverlayPrimitive` records.

Each primitive has:

- Stable primitive id.
- Shape.
- Style.

## Shapes

V0 supports:

- `filledQuad`: center and size.
- `line`: start, end, and thickness.
- `rectOutline`: center, size, and thickness.
- `crosshair`: center, size, and thickness.

Lines now support diagonal segments by converting to rotated quads. That slice is
documented in
[rotated-overlay-line-primitives-mvp.md](rotated-overlay-line-primitives-mvp.md).
The broader text/vector design is captured in
[overlay-text-vector-primitives-design.md](overlay-text-vector-primitives-design.md).
The V1 tessellated vector path is documented in
[tessellated-vector-overlay-path.md](tessellated-vector-overlay-path.md).

## Style

`OverlayStyle` includes:

- RGBA color.
- Layer.
- Depth.

The converter copies style into the generated overlay `SpriteInstance` values so
existing batch sorting and atlas grouping continue to work.

## Native Preview Conversion

`OverlayPrimitiveBatch::to_sprite_batch()` validates primitives, then converts
them into overlay sprite instances using the `preview.overlay` atlas and
`overlay.selection` sprite.

Text labels now use a sibling `OverlayTextLabelBatch` path backed by the
`preview.overlay.text` bitmap atlas. That path is documented in
[bitmap-font-overlay-labels-mvp.md](bitmap-font-overlay-labels-mvp.md).

The current native preview selection outline and origin marker now use:

- `rectOutline` for the animated sprite selection border.
- `crosshair` for the world origin marker.

## Current Limits

- No rich text, localization, kerning, wrapping, or SDF text yet.
- No arbitrary vector paths, arrowheads, caps, joins, or tessellated shapes.
- No hit testing.
- No transform handles yet.
- Screen-space/fixed-pixel sizing exists for text labels only.

## Follow-Ups

- #51: Prototype transform gizmo overlay.
- #80: Prototype selection hit testing MVP.
- #82: Design overlay text and vector primitives.
- #220: Design tessellated vector overlay path.
- #84: Prototype rotate and scale gizmo handles.
- #85: Polish transform gizmo UX.
