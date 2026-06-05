# Rotated Overlay Line Primitives MVP

Issue: #106

This slice implements the first vector-like overlay primitive from
[overlay-text-vector-primitives-design.md](overlay-text-vector-primitives-design.md):
straight line segments rendered as rotated quads.

## Renderer Contract

`SpriteInstance` now includes `rotationRadians`. The default is `0.0` for older
serialized batches. Native preview uploads the rotation as cosine/sine instance
data and rotates each quad in the vertex shader after scale and before offset.

This keeps rotated overlays inside the existing sprite batch path:

- Same atlas grouping.
- Same layer/depth sorting.
- Same tint/style model.
- Same generated overlay atlas.

## Overlay Line Conversion

`OverlayPrimitiveShape::Line` now accepts horizontal, vertical, and diagonal
segments:

- position is the segment midpoint;
- size is `[segmentLength, thickness]`;
- `rotationRadians` is `atan2(deltaY, deltaX)`.

Horizontal lines still produce rotation `0.0`. Vertical lines now produce a
rotated quad instead of swapping width/height, but the visual result remains the
same.

## Why Not Full Vector Paths Yet

Full vector paths are deferred because arrows, curves, polygons, joins, caps,
and filled shapes need either tessellated geometry or a broader material/vector
API. Rotated straight quads cover diagonal guides and handles while preserving
the current renderer batching assumptions. The broader path is tracked in #220
and documented in
[tessellated-vector-overlay-path.md](tessellated-vector-overlay-path.md).

## V0 Limits

- No Bezier curves, arcs, polygons, or SVG import.
- No arrowheads, line caps, or joins.
- No CPU tessellation path yet.
- Rotation applies to sprite quads only; hit testing for rotated overlays is a
  later editor interaction problem.
