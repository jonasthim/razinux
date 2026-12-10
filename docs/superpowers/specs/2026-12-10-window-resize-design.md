# Frameless window resize regression

The user cannot resize the installed Razinux window and reports that Logilux had
the same problem. This is a separate Handoff step1 chrome correction, following
the installed-upgrade recovery task.

## Observed cause and reference boundary

Razinux disables native decorations and supplies a default size, but never emits
`ViewportCommand::BeginResize`. The pinned egui/winit backend already defaults to
resizable windows. The missing custom-frame hit handling is the source defect.

The requested Logilux comparison covers generic UI behaviour only. Its GPLv3
implementation cannot be incorporated into this MIT repository. Implement the
solution independently from Razinux geometry and the pinned toolkit API. No
Logitech protocol/DSP material or OpenRazer is consulted.

## Intended behaviour

- Drag every window edge and corner using the native window-manager gesture.
- Show matching resize cursors, without a new visible frame.
- Keep the supplied 1280 × 800 default appearance and token-based dimensions.
- Select a usable smaller minimum from existing Razinux geometry; document any
  layouts that prevent further shrinking rather than redesigning them.
- Prevent resize presses from also starting title dragging or invoking controls.
- Exclude maximised/fullscreen views, secondary presses and interior-origin drags.
- Preserve normal title dragging, buttons, focus, recording and close handling.

## Acceptance

Exercise real egui input events and returned viewport commands in regressions.
Check default/minimum size policy. Validate actual geometry changes with a real
window manager in a private display if available, without host input or device
access. Distinguish that X11 observation from unmeasured target Wayland behaviour.
Run the repository format, strict Clippy and workspace test requirements.

No vendor behaviour, data/protocol change or new production dependency is needed.
