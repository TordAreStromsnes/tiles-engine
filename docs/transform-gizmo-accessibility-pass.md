# Transform Gizmo Accessibility Pass

Issue: [#110](https://github.com/TordAreStromsnes/tiles-engine/issues/110)

This design defines the accessibility boundary for transform gizmos before the
scene editor relies on them for daily work. The visual overlay can stay focused
on renderer clarity, but every transform action must also be reachable through
editor-owned commands, status, and focusable controls.

## Design Boundary

Rust remains the owner of transform state, validation, handle semantics, snap
settings, axis-lock state, and status text. React/Tauri owns keyboard focus,
announcements, visible focus styling, shortcut display, and settings surfaces.

The canvas overlay should not be the only accessible surface. The editor shell
should expose a focusable transform control group that mirrors the selected
entity and uses the same semantic handles as `TransformGizmoUxState`:

- move free;
- move X;
- move Y;
- rotate;
- scale north-west;
- scale north-east;
- scale south-east;
- scale south-west.

This keeps future native preview, embedded viewport, and side-scroller/top-down
tooling aligned around the same command names instead of pointer-only behavior.

## Keyboard-Only Flow

When a scene entity is selected, the Scene panel should expose a transform
control group after the viewport in tab order. The group should show the current
selection, active transform mode, snap state, axis-lock state, and a cancel
action when a transform is active.

Recommended command flow:

- `Tab` reaches the transform control group from the scene viewport or inspector.
- Arrow keys nudge the selected entity in the active move mode.
- `G` enters move mode when the scene composer owns focus.
- `R` enters rotate mode when the scene composer owns focus.
- `S` enters scale mode when the scene composer owns focus.
- `X` locks a move or scale intent to the X axis.
- `Y` locks a move or scale intent to the Y axis.
- `Shift` applies the active snap increment while held.
- `Enter` or `Space` confirms the active transform.
- `Esc` cancels the active transform and restores the pre-drag state.

Single-key shortcuts must only run when the scene composer or transform control
group owns focus. They must not fire while an input, textarea, contenteditable
surface, menu search, or numeric editor has focus.

Suggested MVP increments:

- unsnapped move: 0.25 world units;
- snapped move: current grid size, default 1.0 world unit;
- unsnapped rotate: 1 degree;
- snapped rotate: current angle increment, default 15 degrees;
- unsnapped scale: 0.05;
- snapped scale: 0.10.

The current pointer bridge uses Shift for snap and temporary pointer modifiers
for axis lock. Keyboard accessibility should prefer explicit `X` and `Y`
commands because Alt, Control, Command, and Option differ by platform and often
belong to the operating system or browser shell.

## Status Announcements

Transform status should be readable as visible text and as announcements. The
current `aria-live="polite"` status is a good starting point, but the editor
should distinguish status categories so screen readers are not flooded during
drag or keyboard repeat.

Recommended behavior:

- Idle and hover changes use polite announcements.
- Active transform start announces selection, mode, snap, and axis-lock state.
- Repeated pointer or keyboard deltas are throttled to roughly 150-250 ms.
- Confirm announces the final action and resulting value when available.
- Cancel and validation errors use assertive announcements.
- Error text should be short and followed by the next available action.

Example announcement shapes:

- "Ready to move Hero on X axis. Snapping off."
- "Moving Hero. Snap grid 1.00. Axis lock X."
- "Transform cancelled. Hero restored."
- "Transform unavailable. Selection has no editable transform."

The status string can stay human-readable in the MVP, but future work should
consider a small typed announcement payload so React can choose polite versus
assertive behavior without parsing prose.

## Target Size And Contrast

Visual handles may remain compact, but their interactive target should be
larger than the visible mark.

MVP guidance:

- Pointer hit targets should be at least 24 by 24 CSS pixels.
- Touch-oriented targets should prefer 44 by 44 CSS pixels when touch support is
  added.
- Focus outlines should be at least 2 CSS pixels and offset enough to remain
  visible against nearby axes.
- Non-text handle graphics should reach at least 3:1 contrast against adjacent
  map/editor backgrounds.
- Text labels and status text should reach at least 4.5:1 contrast.
- Hover, active, focus, and disabled states must not rely on color alone.

Non-color state differences should include at least one of:

- increased stroke width;
- double-ring or outline style;
- handle shape change;
- axis label/status text;
- dashed disabled styling.

## Shortcut Customization

Transform shortcuts should be represented as semantic commands before the editor
adds a full keybinding UI. Recommended command ids:

- `scene.transform.move`
- `scene.transform.rotate`
- `scene.transform.scale`
- `scene.transform.nudge.up`
- `scene.transform.nudge.down`
- `scene.transform.nudge.left`
- `scene.transform.nudge.right`
- `scene.transform.axisLock.x`
- `scene.transform.axisLock.y`
- `scene.transform.snapMomentary`
- `scene.transform.confirm`
- `scene.transform.cancel`

The first settings surface can be read-only if needed: show command names,
platform defaults, and conflicts. Editable shortcut customization can follow as
a broader editor settings feature.

Platform guidance:

- Prefer Command-labeled shortcuts on macOS and Control-labeled shortcuts on
  Windows/Linux when a modifier shortcut is needed.
- Avoid relying only on Alt/Option for required behavior.
- Keep menu items and toolbar buttons as alternatives to single-key shortcuts.
- Display active shortcuts in tooltips and status text only when they are valid
  in the current focus context.

## Risks And Limits

- Native preview overlays may not expose accessibility semantics directly, so
  the React shell needs a mirrored control surface.
- High map zoom and OS display scaling can make visual handles misleading unless
  hit targets are measured in screen pixels.
- Drag announcements can become noisy without throttling.
- International keyboard layouts may make single-key shortcuts less reliable.
- Full app accessibility, localization, and a complete shortcut editor are out
  of scope for this design slice.

## Implementation Follow-Ups

- [#224 Implement keyboard-only transform gizmo controls](https://github.com/TordAreStromsnes/tiles-engine/issues/224)
- [#225 Add transform gizmo accessibility announcements and shortcut affordances](https://github.com/TordAreStromsnes/tiles-engine/issues/225)
- [#222 Apply transform gizmo drags to scene data](https://github.com/TordAreStromsnes/tiles-engine/issues/222)

## Review Checklist

- Keyboard-only users can enter, adjust, confirm, and cancel transform modes.
- Pointer, keyboard, and future command-palette flows share semantic command
  names.
- Visual state is mirrored by status text and announcements.
- Target size and contrast are specified separately from the art style.
- Shortcut defaults have platform alternatives and can become user-configurable
  later.
