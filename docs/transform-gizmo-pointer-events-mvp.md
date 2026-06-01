# Transform Gizmo Pointer Events MVP

Issue: #109

This slice connects scene composer pointer events to the existing transform
gizmo UX state model. The React scene canvas sends pointer phases to the Tauri
command bridge; Rust performs scene selection hit testing, resolves the active
entity gizmo, and updates `TransformGizmoUxState`.

## Event Boundary

The editor sends:

- pointer phase: hover, pointer down, drag, pointer up, or cancel;
- pointer position in renderer screen coordinates;
- scene data and current selected entity id;
- current transform UX state;
- snap and axis-lock modifiers.

Rust owns:

- converting scene entities into selection hit-test bounds;
- mapping pointer coordinates through the scene composer camera;
- choosing hovered or active transform handles;
- preserving snap and axis-lock state in the returned UX state.

## MVP Controls

The first scene viewport path supports these handles:

- free move at the selected entity center;
- X and Y move handles;
- rotate handle;
- four scale handles.

This issue only wires interaction state. Applying transforms to scene data,
polished snapping behavior, accessibility affordances, and richer handle hit
shapes remain future work. Accessibility requirements are specified in
[transform-gizmo-accessibility-pass.md](transform-gizmo-accessibility-pass.md).

## Manual Verification Notes

Verification performed with the local Vite editor smoke surface, with the
Tauri command bridge covered by Rust command tests:

- Opened the Scene panel and confirmed eight transform handles rendered for the
  selected entity.
- Hovered the X move handle and confirmed the status showed the hovered handle.
- Pressed, dragged, and released a handle, then confirmed the active state
  cleared.
- Pressed Shift while dragging and confirmed snap modifier state was reported.
- Verified cancel and axis-lock state transitions through focused Rust command
  tests.

Automated coverage in this slice verifies the same state transitions through
Rust unit tests and TypeScript build checks.

## Follow-Up Issues

- #110: Design Transform Gizmo Accessibility Pass.
- #222: Apply transform gizmo drags to scene data.
- #224: Implement keyboard-only transform gizmo controls.
- #225: Add transform gizmo accessibility announcements and shortcut
  affordances.
