# Text Localization And Rich Text Boundaries

Issue: #218

Tiles Engine has two different text worlds:

- editor/debug overlay labels that help creators inspect the engine;
- user-facing game text that ships inside projects and exported games.

Those worlds should share renderer primitives only when the contract is ready.
They should not share ownership, localization policy, or font licensing rules by
accident.

## Ownership

| Text Surface | Owner | MVP Contract |
| --- | --- | --- |
| Editor overlay labels | `tiles-renderer` plus native preview | ASCII debug labels through `OverlayTextLabelBatch`; bitmap fallback stays available; SDF metrics are a renderer prototype only. |
| Editor panels | React editor | Normal application text owned by the desktop UI, not exported game content. |
| Runtime menus/settings | Rust runtime and game runner | Menu/settings schemas keep stable ids and plain labels now; localized display text should resolve through project string tables later. |
| Dialogue | Rust runtime and game runner | Dialogue assets keep plain text for quick authoring now; localization keys and rich text spans should be added without breaking the plain text fallback. |
| Exported-game UI | Game runner renderer/UI layer | Must load packaged fonts, string tables, and text styling from read-only export content. |

## Localization Metadata

Project content should eventually contain:

- string table assets keyed by stable ids;
- locale ids such as `en`, `nb-NO`, or `ja-JP`;
- fallback locale rules;
- per-string context notes for translators;
- optional plural/gender/select metadata once a real localization library is
  chosen;
- content hashes and schema versions so save/export compatibility can detect
  mismatches.

Dialogue/menu schemas should keep plain text fields during the MVP so creators
can iterate quickly. Localized fields should be additive, for example a stable
`textKey` beside the existing `text`, not a replacement that blocks simple
projects.

## Font Assets And Export

Fonts are assets. They need explicit license/provenance metadata just like
sprites, textures, and audio. Export packages should include only fonts that are
allowed for redistribution in the shipped game, and generated `CREDITS.md` /
`LICENSES.txt` output should include font attributions.

The first runtime UI text path should record:

- font asset id;
- supported scripts or intended locale coverage;
- license and attribution;
- fallback font order;
- whether the font is bundled, project-local, or built-in starter content.

Editor UI fonts do not automatically become game fonts. Built-in starter fonts
should be copied into projects with provenance if a template uses them.

## Rich Text And Shaping

Rich text becomes necessary when a game needs any of:

- styled spans inside a single dialogue line;
- inline icons or controller button glyphs;
- wrapping and pagination that must be stable across platforms;
- non-ASCII scripts;
- bidirectional text;
- font fallback across scripts;
- pluralization or variable interpolation.

Before that point, runtime UI should prefer plain strings, stable ids, and
simple layout constraints. Once shaping is required, it should live in the game
runner/runtime UI layer, not the editor overlay label path.

## Renderer Boundary

`OverlayTextLabelBatch` remains editor/debug text. It can use bitmap labels or
future SDF labels for inspectable overlays, but it should not become the
dialogue/menu text system.

Runtime text needs a separate material/layout path because it must handle font
assets, localization, wrapping, controller focus states, accessibility, and
export packaging. The SDF overlay prototype in
[sdf-overlay-text-prototype.md](sdf-overlay-text-prototype.md) is useful
renderer evidence, not the full runtime UI answer.

## Risks

- Font licenses can silently block export if metadata is missing.
- Shaping libraries may add platform-specific build complexity.
- Rich text markup can become a scripting language if spans are allowed to
  trigger behavior directly.
- Translators need context; string ids alone are not enough.
- Text layout differences can affect save prompts, menus, and dialogue pacing.

## Follow-Up Issues

- [#281 Define Localized String Table Schema](https://github.com/TordAreStromsnes/tiles-engine/issues/281).
- [#282 Define Font Asset Metadata And Export Policy](https://github.com/TordAreStromsnes/tiles-engine/issues/282).
- [#283 Design Runtime Text Layout And Rich Text MVP](https://github.com/TordAreStromsnes/tiles-engine/issues/283).
