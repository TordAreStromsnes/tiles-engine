# Palette Slot System Schema V0

Schema: [../schemas/tiles-palette-slot-system.schema.json](../schemas/tiles-palette-slot-system.schema.json)

Palette slot systems let recipes and assets name color channels with stable,
scoped ids such as:

- `skin.primary`
- `hair.base`
- `shirt.fabric`
- `shirt.trim`
- `boots.leather`
- `lantern.metal`

## Slots

Each slot declares an owner:

- `character`
- `part`
- `attachment`

Required slots must be present in every character-level theme. Optional slots
can be supplied by a theme or by an attachment override.

Slot ids use stable scoped names such as `skin.primary`, `hair.base`, and
`shirt.fabric`. Part-owned slots bind to semantic body part slots; attachment
slots bind to attachment ids so a reusable shirt, boots, or held item can expose
its own material channels.

## Themes

Themes provide character defaults. A theme can recolor skin, hair, clothing, and
equipment together without editing the selected parts.

## Attachment Overrides

Attachment overrides can replace theme bindings for specific attachments. This
lets a shirt, boots, or held item carry its own intended colors while still
participating in a shared theme.

## Binding Reports

Rust exposes a binding report for a selected theme plus attachment ids. The
report includes:

- `resolved`: swatches after applying theme bindings and attachment overrides.
- `missingRequiredSlotIds`: required slots that are not resolved.
- `unusedOptionalSlotIds`: optional slots that are declared but currently unused.

Strict validation still rejects themes that omit required slots. The report is
for editor diagnostics and repair UI, where creators need to see what is missing
or unused without losing the rest of the palette context.

## Limits

- No color harmony tools.
- No AI palette generation.
- No runtime shader palette swap implementation.
