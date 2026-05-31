# Export Manifest License Policy V0

Issue: [#159](https://github.com/TordAreStromsnes/tiles-engine/issues/159)

Exported games must carry enough metadata to audit what shipped without
requiring the Tiles Engine editor to be installed.

## Manifest Fields

`ExportManifest` now includes:

- `distribution`: project default distribution mode plus optional export-time
  override.
- `licenseOutputs`: expected human-readable output paths, currently
  `CREDITS.md` and `LICENSES.txt`.
- `includedAssets`: every shipped asset, template output, generated asset, or
  rule artifact that should appear in credits/license review.
- `validationPolicy`: policy knobs for warn-by-default records and explicit
  hard blockers.

Each included asset records stable asset id, name, kind, shipped files,
content hashes when available, provenance, license metadata, and license status.
The provenance object can represent generated/template content through
`generatedBy`, `generatorVersion`, `generatorRecipeId`,
`generatorRecipePath`, `generatorParametersHash`, `derivedFromAssetId`, and
`derivedFromVersion`.

## Distribution Modes

Supported modes are:

- `privatePlaytest`
- `internalTeam`
- `publicFree`
- `publicCommercial`
- `communityShared`

The export uses `exportOverrideMode` when present; otherwise it uses
`projectDefaultMode`.

## Warn Vs Block Policy

The policy is intentionally conservative and explicit:

- Missing license metadata is a warning by default.
- Missing provenance is a warning by default.
- `redistributionAllowed: false` is a hard blocker.
- `commercialUseAllowed: false` is a hard blocker when the effective
  distribution mode is `publicCommercial`.

This is an engineering policy for export safety, not legal advice. The UI should
show clear wording and allow creators to fix metadata before shipping.

## Human-Readable Outputs

Issue #160 generates these files during development export:

- `CREDITS.md`: creator-facing credits grouped by asset, author, source,
  generator/template, and derived-from chain.
- `LICENSES.txt`: license ids/names, redistribution/commercial flags, and any
  warnings or blockers from the validation policy.

The machine-readable `tiles-export-manifest.json` remains the canonical structured
source for tools and future package validation.
