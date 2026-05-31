# Runtime Save Delta Schema V0

Issue: #156

Runtime save deltas are human-readable JSON files that store mutable runtime
state separately from authored project content. They reference stable ids,
content versions, and content hashes so later storage code can detect when a
save was created against different maps, entities, or assets.

Schema: [../schemas/tiles-runtime-save-delta.schema.json](../schemas/tiles-runtime-save-delta.schema.json)

Sample: [../samples/saves/village.save-delta.json](../samples/saves/village.save-delta.json)

Rust API: `crates/tiles-core::runtime_save_delta`

## Root Metadata

The root `RuntimeSaveDelta` includes:

- `saveSchemaVersion`: delta save schema version, separate from project format.
- `engineVersion` and `runtimeVersion`: compatibility metadata.
- `projectId`, `projectContentVersion`, and `projectContentHash`: the authored
  content snapshot the save was based on.
- `createdAtUtc`, `updatedAtUtc`, and `playtimeSeconds`: save timing metadata.
- `content`: referenced map, entity, and asset ids with saved versions/hashes.
- `migration`: migration status and future migration hook metadata.
- `deltas`: player, map, entity, state, inventory, and asset-instance changes.

## Delta Shape

Deltas are sparse:

- `player` stores current map, position, facing, and optional spawn id.
- `maps` can override layers, door open/locked state, and door state flags.
- `entities` can move an entity, change visibility, persist component state,
  and store entity-scoped state flags.
- `stateFlags` stores game-level flags by scope and key.
- `inventory` stores quantity deltas by inventory and item id.
- `assetInstances` stores changed placed asset instances by stable instance id.

Missing delta entries mean "use authored content." The format should not embed
full map, scene, sprite, or editor documents.

## Layer State Persistence

Map `layerOverrides` store persistent runtime layer state as sparse visibility
and opacity overrides. The Rust runtime writes overrides from persistent layer
actions and restores them into runtime `layerStates` during load.

Temporary layer effects, such as a short roof fade, and session-only changes,
such as a local editor preview toggle, are deliberately excluded from save
deltas. They can affect the active runtime session without becoming player save
data.

## Mismatch Detection

`RuntimeSaveDelta::detect_content_mismatches()` compares saved content metadata
against a current `RuntimeSaveContentManifest`. It reports project id mismatch,
missing current content, version mismatch, and hash mismatch while preserving the
saved and current version/hash values for UI or migration logic.

## Migration Boundary

Migration execution is explicitly later work. V0 only stores migration metadata
and validates that migration hook ids and notes are well-shaped. Future storage
can classify old saves, back them up, migrate, and revalidate according to
[runtime-save-migration-strategy.md](runtime-save-migration-strategy.md).

The existing snapshot save path remains intact until playtest/export storage is
updated to consume delta saves.
