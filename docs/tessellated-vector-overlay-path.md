# Tessellated Vector Overlay Path

Issue: #220

The current overlay path converts simple primitives into sprite quads. That is
still the right MVP for selection rectangles, crosshairs, straight guides, and
bitmap text. Richer editor overlays need a separate V1 path so arrows, caps,
joins, curves, polygons, and filled regions do not become one-off sprite hacks.

## Options

| Option | Strengths | Weaknesses |
| --- | --- | --- |
| CPU tessellation to overlay meshes | Deterministic, testable in Rust, works across GPU backends, can support caps/joins/fills/curves with one contract. | Adds a second overlay render path and needs batching rules for mesh vertices. |
| GPU line rendering | Potentially fewer CPU vertices for simple lines. | Backend behavior for wide lines, joins, caps, and antialiasing is inconsistent; hard to test without GPU snapshots. |
| Expanded sprite/material shapes | Reuses current sprite batch and atlas grouping for small arrows/icons. | Becomes ad hoc for curves, joins, filled polygons, and hit testing. |

## Recommendation

Use CPU tessellation into a dedicated `OverlayMeshBatch` once V0 primitives are
not enough.

The V1 renderer contract should be:

- editor/runtime code submits stable vector primitives;
- Rust validates and tessellates primitives into colored overlay mesh vertices;
- native preview renders overlay meshes in a pass after scene sprites and before
  or alongside existing overlay sprites;
- hit testing stays source-geometry based rather than reading triangles back
  from the renderer.

This keeps the current sprite overlay path available for simple primitives while
giving richer tools a predictable mesh path.

## Proposed Data Shape

Future `OverlayVectorBatch`:

- stable batch id;
- ordered vector primitives;
- style with color, layer, depth, stroke width, fill mode, cap, join, miter
  limit, and coordinate space;
- path commands: move, line, quadratic, cubic, close;
- optional tool metadata for hit testing.

Future `OverlayMeshBatch`:

- stable batch id;
- vertices with position, color, layer, depth, primitive id, and optional
  antialias fringe metadata;
- indices for triangle lists;
- source primitive bounds for culling and diagnostics.

The concrete V1 contract starts in
[Overlay Mesh Batch Contract](./overlay-mesh-batch-contract.md).
The first CPU tessellation slice is documented in
[Vector Overlay Stroke Tessellation](./vector-overlay-stroke-tessellation.md).

The first implementation can restrict paths to polylines, arrowheads, bevel or
round joins, and filled convex polygons. Curves can flatten to polylines with a
fixed tolerance before full curve tessellation is needed.

## Batching And Rendering

Overlay meshes should not be packed into `SpriteBatch`. They need their own
vertex/index buffers and shader path because they have no atlas source rect and
their geometry is not always rectangular.

Sorting should preserve the existing overlay expectations:

- sort by layer, then depth, then source order;
- keep selection/debug overlays deterministic;
- avoid cross-batch reordering that breaks tool affordances.

The existing `OverlayPrimitiveBatch::to_sprite_batch()` remains the fallback for
filled quads, simple lines, outlines, and crosshairs.

## Hit Testing

Hit testing should use the vector source geometry and tool-specific tolerances:

- stroke distance for paths;
- point-in-polygon for fills;
- explicit handle radii for gizmo handles;
- bounding boxes for culling before detailed tests.

Do not depend on tessellated triangle hits as the only source of truth. The
editor interaction model needs stable semantic handles, not anonymous triangles.

## Risks

- A broad path API can grow into an SVG implementation by accident.
- Round joins and antialiasing can produce many vertices.
- Screen-space stroke widths require camera/surface data, similar to text label
  sizing.
- Hit testing can drift from rendered geometry if tolerances are not shared.
- A dependency such as `lyon` may be useful later, but should be introduced only
  with a focused implementation issue and tests.

## Follow-Up Issues

- [#285 Prototype Overlay Mesh Batch Contract](https://github.com/TordAreStromsnes/tiles-engine/issues/285).
- [#286 Prototype CPU Tessellation For Vector Overlay Strokes](https://github.com/TordAreStromsnes/tiles-engine/issues/286).
- [#287 Design Vector Overlay Hit Testing Model](https://github.com/TordAreStromsnes/tiles-engine/issues/287).
