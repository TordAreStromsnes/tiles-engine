# Local Hybrid Project History System V0

Issue: #161

Project history is an editor-owned recovery log for meaningful grouped actions.
It is local to the machine in MVP, stored by the app outside the `.tilesproj`,
and designed so project files stay clean, portable, and Git-friendly.

Schema: [../schemas/tiles-project-history.schema.json](../schemas/tiles-project-history.schema.json)

Sample: [../samples/history/starter.project-history.json](../samples/history/starter.project-history.json)

Rust API: `crates/tiles-core::project_history`

## Storage Boundary

History metadata uses `storageProfile: "localAppManaged"`. The editor resolves
that profile to an OS app-data/cache location keyed by project id. Metadata may
store relative paths such as `snapshots/...`, `deltas/...`, and `blobs/...`, but
it must not store local absolute paths.

The `.tilesproj` remains the authored source of truth. History files are
recoverability data, not project content, and should not be required to open,
export, or share a project.

## Entry Model

Each history entry is immutable after creation and records:

- Stable `id`.
- UTC timestamp and creator-facing `summary`.
- `author` kind plus local id or display name.
- Grouped `actionKind`.
- Project content hashes before and after the action.
- Storage status and storage kind.
- Changed files with before/after hashes and relative artifact paths.

Editor commands should create one entry per meaningful action, not one entry per
low-level pointer event. Examples: "painted terrain stroke", "imported sprite
PNG", "regenerated starter map", and "changed character proportions".

## Hybrid Storage

The system uses a hybrid strategy:

- `fullSnapshot`: full project snapshot at boundaries such as project creation,
  project open, import, generator run checkpoints, or manual checkpoints.
- `delta`: structured action records for normal editor operations.
- `changedFiles`: file-level records when a command naturally produces changed
  files without a richer command delta.

JSON and text files can use `textDiff` or `structuredDelta` when that is smaller
and reversible. PNG sprite files and other binary data should use
`snapshotCopy` or `binaryCopy`; they are copied and hashed rather than text
diffed. That keeps pixel-sprite history predictable and avoids expensive,
fragile binary patch behavior in the MVP.

## Retention Policy

The metadata represents retention with:

- `keepLastActions`: recent actions always kept.
- `keepHourlySnapshotsForHours`: hourly snapshots kept for recent work.
- `keepDailySnapshotsForDays`: daily snapshots kept for older work.
- `maxStorageMegabytes`: soft local storage cap.

Retention may prune old storage artifacts and mark entries as `pruned`, but it
should not rewrite kept entries in place. Later implementation should compact by
creating new snapshots and retiring older artifacts.

## Initial Recording Slice

Issue #162 adds the first local writer:

- Project creation records one `projectCreated` full-snapshot entry.
- Single sprite import records one `import` delta entry.
- Batch sprite import records one grouped `import` delta entry, even when one
  item in the batch fails after earlier items succeeded.
- History paths are returned to the desktop editor result panels for manual
  verification.

This is the first coalescing rule: batch import is one meaningful action, not
one action per successful PNG. Future high-frequency controls such as sliders,
typing, brush drags, and timeline scrubbing should use the same grouping model:
buffer tiny events in editor state and commit one history entry when the gesture
or focused edit completes.

## Restore Behavior

Issue #163 adds the first restore workflow. The desktop editor can list local
history entries for the active project, show affected project-relative files,
and restore retained `fullSnapshot` entries as a separate recovery project
folder. The current `.tilesproj` is never overwritten by this workflow.

Delta and changed-file entries stay visible in the list but are not restored in
this slice. Their metadata reports a recoverable status so the creator can see
why a copy restore is unavailable. Entries whose artifacts were pruned by
retention are also listed for audit value, but cannot produce a recovery copy.

Direct overwrite restore is intentionally deferred because incorrect reverse
deltas could destroy work. Replay-based delta restore, hash validation UI, and
"replace current project" confirmation belong in later slices after restore as
copy is boring and trustworthy.

## Risks

- Diff correctness is hard for nested JSON edits and future custom asset
  formats.
- History storage can grow quickly if generated sprites, atlases, or map
  snapshots are copied too often.
- Restore UX needs to make "copy", "preview", and "replace current project"
  visually distinct.
- Pruned entries can remain useful for audit trails but cannot always restore.

## Follow-Up Issues

- #162: implement local history storage adapter and meaningful action recording.
- #163: implement restore-as-copy workflow and hash validation.
