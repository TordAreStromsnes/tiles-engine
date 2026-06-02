# Batch Sprite Image Import Prototype

Issue: [#123](https://github.com/TordAreStromsnes/tiles-engine/issues/123)

This slice turns sprite image import from a single-file workflow into a small
batch review workflow. It stays project-local and PNG-only for the MVP.

## Scope

- Let creators paste multiple sprite source paths into the Assets panel.
- Build editable review rows with generated asset ids, display names, source
  paths, and project-relative target paths.
- Reuse the single-image Rust import path for validation, PNG metadata loading,
  file copying, registry insertion, and history capture.
- Keep per-file command results visible after import so creators can fix failed
  rows without losing successful imports.

## Runtime Boundary

React owns the batch source text, review rows, selected row, and per-row status
display. Rust owns desktop project validation, local file access, PNG metadata
loading, registry validation, duplicate-id checks, history capture, and partial
success accounting.

The desktop command is `persist_batch_sprite_asset_import`. It accepts:

- `projectRoot`
- `imports[]`
- `assetId`
- `name`
- `sourcePath`
- `targetPath`

It returns:

- `ok`
- `message`
- `importedCount`
- `failedCount`
- `warningCount`
- `results[]`
- `historyPath`

Each result preserves the source row index, asset id, source path, status
message, optional warnings, optional metadata, optional registry entry, and
copied path.

## Duplicate Handling

Generated asset ids are reserved against existing registry ids and earlier rows
in the same review list. If a creator manually enters an explicit duplicate
asset id, Rust rejects the duplicate row before inserting another registry
entry. Successful earlier rows remain saved, which keeps mixed batches useful
without corrupting the registry.

## Deferred Work

- Recursive folder picking.
- Thumbnail previews before import.
- Duplicate-image detection by content hash.
- Non-PNG image formats.
- Asset pack installation or publishing.
- AI-generated metadata.

## Verification

- `cargo test -p tiles-engine-desktop batch_sprite_import`
- `node .\node_modules\typescript\bin\tsc --noEmit` from `apps/desktop`
- `cargo test -p tiles-core sprite_images`

Manual editor smoke opened the local Vite preview at
`http://127.0.0.1:5177`, switched to Assets, rebuilt a batch review with:

- `assets/sprites/hero.png`
- `assets/sprites/not-a-png.txt`
- `assets/sprites/npc.png`

The Assets panel showed three review rows with generated metadata, retained the
single-image import controls, and kept the batch import action gated for the
desktop shell.
