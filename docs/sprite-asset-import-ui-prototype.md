# Sprite Asset Import UI Prototype

Issue: [#102](https://github.com/TordAreStromsnes/tiles-engine/issues/102)

This slice adds the first creator-facing path for registering a local PNG sprite
image from the desktop editor. It is a development workflow and does not publish
or package assets.

## Scope

- Add an Assets panel form for a single sprite image import request.
- Validate asset id, display name, project-relative source path, PNG format, and
  image dimensions through Rust.
- Show loaded metadata and the generated asset registry entry.
- Persist a selected desktop PNG into the project asset folder and write a
  durable asset registry entry.

## Runtime Boundary

React owns the form state and status display. The Rust side owns source path
validation, PNG metadata loading, and asset registry entry validation.

The prototype command is `preview_sprite_asset_import`. It returns:

- `ok`
- `message`
- `metadata`
- `registryEntry`

Browser preview mode uses the same validation shape with synthetic 32 x 32 PNG
metadata so the editor surface can be smoke-tested without local file access.

## Persistent Import MVP

Issue [#126](https://github.com/TordAreStromsnes/tiles-engine/issues/126)
adds the desktop write path through `persist_sprite_asset_import`. The command
copies one local PNG into a project-relative target path, records width/height,
stores a content hash on the registry entry and source file ref, marks license
metadata as `incomplete`, and records import provenance placeholders.

The registry entry uses the copied project path as `source` and `spriteSource`
path. Absolute desktop source paths stay outside canonical project references
and are only used to read the file being imported. The import rejects duplicate
asset ids, existing target files, unsupported extensions, malformed PNG data,
absolute target paths, and target paths outside `assets/`.

## Deferred Work

- The first batch sprite image import prototype is tracked in
  [batch-sprite-image-import-prototype.md](batch-sprite-image-import-prototype.md).
- Asset library browsing, thumbnails, copy-to-project behavior, non-PNG formats,
  and packaged asset publishing are deferred.

## Batch Review MVP

Issue [#167](https://github.com/TordAreStromsnes/tiles-engine/issues/167)
keeps the batch flow command-first. The Assets panel lets creators paste or type
multiple PNG source paths, build a review list, edit generated asset ids, names,
and target paths, then call the existing `persist_batch_sprite_asset_import`
command from #128.

The editor does not yet own recursive folder picking, asset pack installation,
AI metadata, or duplicate-image detection. Per-file command results stay visible
after import so incomplete license/provenance warnings and failed rows can be
fixed without hiding partial successes.

## Manual Verification Record

Local headless editor smoke opened the built preview, stayed on Assets, validated
the default PNG import request in browser fallback mode, added it to the
session registry, then changed the source path to `../hero.png` and confirmed
the visible validation error.
