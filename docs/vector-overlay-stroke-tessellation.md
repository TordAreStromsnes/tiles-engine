# Vector Overlay Stroke Tessellation

Issue: #286

This prototype turns simple source vector geometry into the
[Overlay Mesh Batch Contract](./overlay-mesh-batch-contract.md). It is a Rust
CPU tessellation path intended for editor overlays that need more than the
current sprite-backed `OverlayPrimitiveBatch` can express.

## Supported Shape Slice

- Polylines tessellate into deterministic segment quads.
- Stroke caps support butt, square, and round modes.
- Joins support bevel, miter, and round modes through small deterministic join
  meshes.
- Start and end arrowheads tessellate into explicit triangles.
- Filled convex polygons tessellate into triangle fans.
- Degenerate segments and degenerate polygons return diagnostics instead of
  panicking or producing invalid index buffers.

The output validates as `OverlayMeshBatch`, so bad source ids, colors, bounds,
indices, and fringe metadata are caught before a native renderer consumes it.

## Limits

The current implementation favors predictable geometry over final visual
quality:

- round caps and joins use fixed low-segment fans;
- joins are simple local meshes, not full mathematically exact path joins;
- miter joins clamp the miter radius to keep early geometry bounded;
- stroke width is world-space, not screen-space;
- curves are not implemented yet, but `flatteningTolerance` is part of the
  request shape for future curve flattening.

## Dependency Decision

No tessellation dependency is added in this slice. The hand-rolled code is small
enough for straight segments, joins, caps, arrowheads, and convex fills. A
focused dependency such as `lyon` should be reconsidered when we add Bezier
paths, high-quality round joins, fill rules, or SVG-like path import.

## Next Renderer Slice

The native preview still needs a dedicated mesh render pass (#291). Until that
exists, the tessellator is a validated data path and test target rather than a
visible GPU feature.
