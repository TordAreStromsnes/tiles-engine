# Project Format V0

Tiles Engine projects are local folders ending in `.tilesproj`. The V0 format
is intentionally visible and Git-friendly so early creators and contributors can
inspect, diff, and repair project data.

## Folder Shape

```text
my-game.tilesproj/
  manifest.json
  asset-registry.json
  assets/
    sprites/
    tilesets/
    animations/
  maps/
  scenes/
  rules/
  exports/
```

V0 only requires the root files and top-level folders. Nested folders such as
`assets/sprites/` are recommended conventions for upcoming asset issues.

## Manifest

`manifest.json` identifies the project and records folder conventions.

Schema: [../schemas/tiles-project-manifest.schema.json](../schemas/tiles-project-manifest.schema.json)

Example:

```json
{
  "schemaVersion": 0,
  "engineVersion": "0.1.0",
  "project": {
    "id": "my-game",
    "name": "My Game",
    "gameTypeTargets": ["topDown", "sideScroller"]
  },
  "folders": {
    "assets": "assets",
    "maps": "maps",
    "scenes": "scenes",
    "rules": "rules",
    "exports": "exports"
  },
  "template": {
    "templateId": "template.project.top-down-adventure.starter.v0",
    "templateVersion": 0,
    "generatorId": "tiles-engine.project-template.top-down-adventure-starter.v0",
    "generatedWithTilesVersion": "0.1.0",
    "starterContent": true,
    "movementModel": "gridFourWay",
    "safetyBudgetProfileId": "safety.top-down-rpg.standard.v0"
  }
}
```

`template` is optional for older or hand-authored projects. New projects created
through the desktop template flow include it so starter content and safety
defaults are traceable. `safetyBudgetProfileId` points to a profile from
[runtime-safety-budget-schema-v0.md](runtime-safety-budget-schema-v0.md).

## Asset Registry

`asset-registry.json` lists reusable project assets. It does not define every
asset schema; it points to typed asset files that later issues will define.
Sprite assets are defined by
[sprite-asset-schema-v0.md](sprite-asset-schema-v0.md).

Schema: [../schemas/tiles-asset-registry.schema.json](../schemas/tiles-asset-registry.schema.json)

Durable sample:
[../samples/projects/durable-asset-registry.v0.json](../samples/projects/durable-asset-registry.v0.json)

Example:

```json
{
  "schemaVersion": 0,
  "assets": [
    {
      "id": "sprite.hero",
      "name": "Hero",
      "kind": "sprite",
      "source": "assets/sprites/hero-idle.png",
      "tags": ["character", "humanoid"],
      "sourceSchemaVersion": 0,
      "contentHash": "sha256:hero-idle-png",
      "files": [
        {
          "path": "assets/sprites/hero-idle.png",
          "role": "source",
          "contentHash": "sha256:hero-idle-png"
        }
      ],
      "provenance": {
        "author": "Tiles Engine",
        "createdWithTilesVersion": "0.1.0"
      },
      "licenseStatus": "incomplete",
      "spriteSource": {
        "sourceType": "singleImage",
        "path": "assets/sprites/hero-idle.png",
        "width": 32,
        "height": 48,
        "frames": [
          {
            "id": "default",
            "rect": { "x": 0, "y": 0, "width": 32, "height": 48 },
            "pivot": { "x": 16.0, "y": 44.0 },
            "tags": ["front", "idle"]
          }
        ]
      }
    }
  ]
}
```

Stable asset ids are the canonical references used by maps, animation clips,
scene entities, runtime saves, export manifests, and future community packages.
Paths are editable project metadata: creators may reorganize files without
changing the asset id that downstream data references.

`spriteSource` can describe either a `singleImage` with one frame or a
`spriteSheet` with many frames and optional grid metadata. Frame ids are stable
sub-references for animation clips, map placements, and scene entities. Optional
frame pivots describe the pixel-space anchor for placement and future rig-aware
animation. This lets one image represent one sprite, a directional sprite set,
or many animation frames without assuming one file always equals one asset.
Manual and irregular sprite-sheet slicing is later editor work; V0 only records
explicit frame rectangles and grid-slice metadata.

## V0 Rules

- Project ids and asset ids must be non-empty and stable.
- Asset ids must be unique inside the registry.
- Asset sources must be relative to the `.tilesproj` folder.
- Asset ids, not file paths, are the durable references used by other project
  files.
- Top-down is the first project template target.
- Side-scroller is a future project template target.
- Isometric and 2.5D are represented as planned targets, not MVP promises.

## Follow-Up Boundaries

- [#126](https://github.com/TordAreStromsnes/tiles-engine/issues/126) persists
  single sprite imports as project assets.
- [#128](https://github.com/TordAreStromsnes/tiles-engine/issues/128)
  prototypes batch sprite import with metadata.
- [#129](https://github.com/TordAreStromsnes/tiles-engine/issues/129)
  introduces the read-only asset library browser documented in
  [asset-library-browser-mvp.md](asset-library-browser-mvp.md).

## Rust API

The first API lives in `crates/tiles-core::project`:

- `TilesProject::starter(project_id, project_name)`
- `save_project(project, root)`
- `load_project(root)`
- `TilesProject::validate()`

Validation is deliberately stricter than plain JSON parsing so the editor can
surface useful project repair errors later.
