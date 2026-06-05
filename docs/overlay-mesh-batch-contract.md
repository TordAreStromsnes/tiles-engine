# Overlay Mesh Batch Contract

Issue: #285

This is the first concrete data contract from the
[tessellated vector overlay path](./tessellated-vector-overlay-path.md). It
keeps richer editor overlays out of `SpriteBatch` while preserving the existing
`OverlayPrimitiveBatch::to_sprite_batch()` fallback for simple quads, lines,
outlines, crosshairs, and text overlays.

## Ownership

The renderer crate owns the serializable mesh batch shape:

- `OverlayMeshBatch` carries a stable id, triangle-list vertices, indices, and
  source primitive metadata.
- `OverlayMeshVertex` carries position, color, layer, depth, source order, and
  the semantic source primitive id.
- `OverlayMeshSourcePrimitive` carries the source primitive id, bounds, layer,
  depth, and source order for culling, diagnostics, and later hit testing.
- Optional `OverlayMeshAntialiasFringe` metadata can describe future fringe
  vertices without requiring a render pass now.

The editor and future tessellators can build these batches, but native preview
will consume them through a separate overlay mesh pass rather than atlas-backed
sprite instances.

## Validation

The current contract validates:

- non-empty batch and source primitive ids;
- duplicate source primitive ids;
- finite source bounds with `min <= max`;
- finite vertex positions, depths, and color channels in `0..=1`;
- non-empty vertex source primitive ids that reference known source primitives;
- optional antialias fringe distance and coverage;
- triangle-list index count and index bounds.

This catches malformed tessellation output before a native renderer attempts to
upload vertex/index buffers.

## Sorting Metadata

Vertices and source primitives both carry `layer`, `depth`, and `source_order`.
The native mesh render pass can later sort by layer, then depth, then source
order, matching the existing overlay expectation without forcing mesh geometry
through the sprite overlay atlas.

## Follow-Up

The next slice is CPU tessellation for vector overlay strokes (#286), documented
in [Vector Overlay Stroke Tessellation](./vector-overlay-stroke-tessellation.md).
That work should produce deterministic `OverlayMeshBatch` output for polylines,
caps, joins, arrowheads, and degenerate-path diagnostics.
