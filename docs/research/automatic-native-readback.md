# Automatic native device readback

The automatic scheduler reuses the established native read-only transactions
in [Naga status](naga-read-state.md), [button assignments](naga-button-assignment.md),
[polling](naga-polling.md), [lighting](naga-lighting.md), [effects](naga-effects.md),
and [Viper Mini DPI](viper-mini-dpi.md). Those studies retain the original
reference artifact hashes, REA evidence and Linux observations for the
existing supported read contracts. This change alters desktop scheduling
and presentation.

Discovery queues the available read-only operations for each eligible mouse
connection, including sensitivity and polling, power, sensor, assignments,
brightness, effects, battery and on-board profiles where supported. The
wired wheel-effect trial and simulated Viper button lab use their existing
feature and transport gates. Reads run through the existing resident admission
and device locks. Performance is prioritised across attached mice, and an
open device page can prioritise its own pending settings. Receiver link,
identity and firmware queries share the same scheduler.

Gear displays a concise cached performance summary. Performance, Buttons,
Lighting and Device use the same per-connection read controllers, preserving
completed observations and in-progress reads across navigation. Optional
Refresh actions can recheck individual settings, and Rescan invalidates the
cache. Disconnection, a confirmed receiver link loss or a newly unknown
previously active link invalidates affected observations. An idle receiver
is not queried for mouse settings. A confirmed unique wired-and-receiver pair
uses the wired connection for its Gear readbacks. Existing focused sideplate
monitoring and explicit hardware Apply gates remain in place. The keyboard
laboratory Keys page retains automatic assignment loading on entry.

The isolated GUI tests exercise both recorded mouse families, automatic
receiver firmware, page loading, sideplate monitoring, disconnect
invalidation and existing explicit setting application. They use inert
providers and send no hardware reports. A new multi-device regression
checks that both attached eligible mice are read once without any
click and are reread on Rescan. A dedicated regression verifies all eight
normal Naga mouse readbacks complete on Gear before opening any settings
page, and entering those pages does not repeat the successful reads. Physical support continues to depend on
the specific model and transport evidence above.
