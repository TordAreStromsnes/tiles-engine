# Character Bake Manifest Pipeline

Schema: [../schemas/tiles-character-bake-manifest.schema.json](../schemas/tiles-character-bake-manifest.schema.json)

Manifest sample: [../samples/bakes/hero.character-bake-manifest.json](../samples/bakes/hero.character-bake-manifest.json)

Baked metadata sample: [../samples/bakes/hero.baked-sprite-sheet.metadata.json](../samples/bakes/hero.baked-sprite-sheet.metadata.json)

The character bake manifest pipeline is Rust-owned. It turns editable character
data into deterministic bake metadata, then the Rust sprite sheet baker composes
pixel-safe layer PNGs into a baked character sprite sheet.

## Inputs

The MVP pipeline takes:

- humanoid character recipe
- semantic rig
- semantic attachments
- palette theme id
- forced attachment ids

## Output

The manifest contains:

- recipe, rig, and body-plan ids
- enabled directions
- baked output targets
- resolved palette bindings
- placeholder frame rectangles
- optional event markers and named boxes copied from animation timelines
- warnings from recipes and forced or incomplete attachment metadata

The baked sprite sheet metadata contains:

- PNG path, dimensions, and deterministic content hash
- baked frame rectangles copied from the bake manifest
- manifest diagnostics preserved for editor/runtime visibility
- asset registry metadata that lets export and runtime reference the baked PNG
  and sidecar metadata

## Diagnostics

Invalid references return deterministic diagnostics instead of partial manifests.
Warnings stay in successful manifests so the editor can show force-used
compatibility decisions. The sprite sheet baker preserves manifest diagnostics in
the baked metadata and fails if pixel-safe rig capabilities, layer image inputs,
or manifest diagnostics include errors.

## Limits

- PNG composition is pixel-safe only: integer translation, no rotation, no skew,
  and no non-uniform scaling.
- Animation timeline baking is metadata-only for now; runtime consumption of
  event markers and named boxes lands later.
- No creature body plans beyond humanoid.
- No renderer implementation.
