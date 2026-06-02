# Semantic Character Attachment Schema V0

Schema: [../schemas/tiles-semantic-attachment.schema.json](../schemas/tiles-semantic-attachment.schema.json)

Samples:

- [../samples/attachments/basic-shirt.semantic-attachment.json](../samples/attachments/basic-shirt.semantic-attachment.json)
- [../samples/attachments/simple-boots.semantic-attachment.json](../samples/attachments/simple-boots.semantic-attachment.json)
- [../samples/attachments/held-lantern.semantic-attachment.json](../samples/attachments/held-lantern.semantic-attachment.json)

Semantic attachments describe clothing and equipment before any baked PNG
composition happens. They bind a reusable source asset to body-plan slots,
declare palette channels, and define per-direction offsets.

## Attachment Records

Each attachment records:

- `kind`: currently `clothing` or `equipment`.
- `sourceAssetId`: the stable asset registry id for the reusable source image or
  part asset.
- `compatibleBodyPlanIds`: body plans where the attachment is expected to work.
- `targetSlots`: semantic body slots the attachment binds to.
- `coveredSlots`: slots visually covered by the attachment, such as a shirt
  covering `bodyBase`.
- `layerOrder`: coarse draw order before per-direction offsets are applied.
- `paletteSlots`: palette channels exposed for creator customization.
- `directionOffsets`: per-view placement, rotation, and z-order adjustments.

## Compatibility

Attachments declare:

- `compatibleBodyPlanIds`
- `targetSlots`
- `coveredSlots`
- `compatibilityMode`

`strict` attachments should fail when used on an incompatible body plan or slot.
`warnAndAllow` attachments can be forced by the editor while returning
compatibility warnings. This supports experimentation without losing metadata
about risky outfit choices.

The compatibility report separates `ok` from `forced`. A warn-and-allow
attachment without explicit force still reports warnings and stays invalid; with
force, it becomes valid while preserving the warnings for recipe metadata and
future bake diagnostics.

## Direction Offsets

Each offset records:

- `direction`
- `offset`
- `rotationDegrees`
- `zIndexOffset`

Direction names match the humanoid character recipe and animation clip schemas:
`front`, `back`, `left`, `right`, and `topDown`.

## Layering

`layerOrder` is the coarse ordering value. `zIndexOffset` lets a held item or
clothing piece shift in one direction without changing the whole attachment.

## Sample Coverage

The sample set intentionally covers a shirt, boots, and a held lantern so the
schema exercises ordinary clothing, body-part coverage, equipment, palette
slots, and non-zero directional offsets.

## Limits

- No inventory gameplay.
- No cloth simulation.
- No baked image composition.
- No visual attachment editor.
