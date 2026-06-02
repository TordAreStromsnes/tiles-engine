# Asset Library Browser MVP

Issue: [#129](https://github.com/TordAreStromsnes/tiles-engine/issues/129)

The asset library browser is the first read-only editor surface for durable
project assets. It lets creators see what has been imported or generated before
later issues add tagging, thumbnails, pack browsing, and mutation workflows.

## MVP Behavior

- Registered assets are listed by asset kind in the Assets panel.
- The browser supports simple text search across asset name, id, kind, source,
  license status, and tags.
- Assets without thumbnails use a clear kind-based placeholder.
- Selecting an asset opens inspector metadata for kind, source, license status,
  provenance, sprite size, file count, tags, and content hash.
- License and provenance status remain visible in the list and inspector so
  incomplete, unknown, restricted, and complete states are easy to spot.
- The browser does not mutate the registry except through existing sprite import
  flows that add imported assets to the list.

## Sample Fixture

The populated registry fixture is
[../samples/projects/durable-asset-registry.v0.json](../samples/projects/durable-asset-registry.v0.json).
It demonstrates:

- a complete single-image sprite asset,
- a sprite-sheet source with frame metadata,
- license metadata,
- provenance metadata,
- stable asset ids and project-relative file paths.

The React fallback fixture also keeps incomplete and unknown license states in
view so the editor can be smoke-tested before a desktop project is opened.

## Out Of Scope

- Full tagging and metadata editing.
- Community asset pack browsing.
- Visual diff or asset history.
- Real thumbnail rendering from PNG files.
- Registry mutation from browser selection.

## Verification

For this MVP, verification should cover:

- frontend typecheck/build,
- opening the Assets panel,
- confirming grouped assets render,
- confirming missing thumbnails show placeholders,
- searching by name/id/tag/source/license status,
- selecting an asset and confirming inspector metadata appears,
- confirming incomplete or unknown license/provenance state is visible.
