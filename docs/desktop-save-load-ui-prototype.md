# Desktop Save/Load UI Prototype

Issue: [#68](https://github.com/TordAreStromsnes/tiles-engine/issues/68)

This slice adds a thin save/load workflow to the Tauri desktop shell. It is a
prototype for testing runtime save snapshots from the local editor, not a final
production storage system.

## Scope

- The editor has a `Saves` panel with default development slots plus any
  project playtest saves found in storage.
- The panel can refresh slots, save a runtime snapshot, load a runtime snapshot,
  delete a selected save, reset all playtest saves, and show success or error
  status.
- The Rust side owns local storage, JSON serialization, and validation against
  the runtime save snapshot model.
- The React side only chooses a slot and displays returned metadata.

## Playtest Storage

Playtest saves are written below a project-scoped OS cache path:

```text
Windows: %LOCALAPPDATA%\Tiles Engine\playtest-saves\<project-id>
macOS:   ~/Library/Caches/Tiles Engine/playtest-saves/<project-id>
Linux:   $XDG_CACHE_HOME/tiles-engine/playtest-saves/<project-id>
```

Each slot is stored as:

```text
<slot-id>.runtime-save.json
```

Slot ids are intentionally restricted to letters, numbers, hyphens, and
underscores. The current UI exposes `slot-1`, `slot-2`, and `slot-3` by
default, and it also lists discovered project save files.

## Runtime Data Used

The save command writes a `RuntimeSaveSnapshot`, currently seeded from the
sample runtime snapshot and stamped with the selected development slot id. The
load command deserializes the snapshot, validates it, and returns slot metadata
such as profile, slot id, project id, scene id, active map, player entity,
elapsed seconds, and created timestamp. Invalid or corrupt saves remain visible
as occupied slots with `invalidReason` so they can be deleted or reset without
crashing the panel.

This keeps the prototype connected to runtime snapshot data instead of
editor-only scene state. Later runtime work can replace the seeded sample with
live simulation state without changing the UI contract.

## Deferred Work

Packaged/exported-game storage locations are deliberately out of scope for this
prototype. The follow-up issue is:

- [#99 Implement Exported Game Save Storage Adapter](https://github.com/TordAreStromsnes/tiles-engine/issues/99)

## Manual Verification Notes

Manual desktop verification target:

1. Run `npm run desktop:dev` from `apps/desktop`.
2. Open the `Saves` panel.
3. Save `slot-1`.
4. Confirm the slot metadata appears and the storage path points at
   the OS cache `playtest-saves/<project-id>` folder, not the project folder.
5. Load `slot-1` and confirm a success message appears.
6. Delete `slot-1` and confirm it returns to an empty slot.
7. Save two slots, then reset all playtest saves and confirm the listed slots
   are empty again.
8. Refresh slots and confirm saved metadata remains visible when saves exist.

Automated coverage currently checks project-scoped playtest path selection,
slot validation, empty metadata, slot listing, invalid save metadata,
single-slot delete, reset-all behavior, and save/load round-trip behavior from
the Rust command helpers.
