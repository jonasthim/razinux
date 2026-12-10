# Home USB connection grouping

One bounded Home presentation task, separate from the backend association work.
Keep the supplied Home chrome, typography, shared card/button metrics, internal
scrolling and default 1280 × 800 geometry. Native inventory remains metadata,
without mapped capabilities or a working Configure action. Demonstration Home
tiles/list and empty/setup/error paths retain their existing behaviour.

Consume `InventoryView::usb_connections()` and group only its observed USB
connection handles. Each existing-style native card uses escaped USB product
text, `Recognised only`, vendor/product IDs and its HID-interface count. A shared
standard details disclosure reveals the unchanged raw HID product, transport,
interface number and escaped endpoint path for diagnostics. Closed cards do not
repeat raw kernel product names. Unresolved interfaces remain individual cards;
never infer a group from VID/PID/name, wireless children or stable identity.

The header counts USB devices separately from all raw HID interfaces and names
any unresolved count. Cached/failure/refresh/observation-age labels remain honest.
If the core rejects association data, do not claim grouped devices; retain the
individual diagnostic observations with an explicit grouping failure.

The actual read-only Linux observation is retained in main at
`.analysis/evidence/device-management-two-mice-current/usb-parent-observation.json`:
one Naga Pro `0090` USB parent has five HID interfaces, and one Viper Mini `008a`
parent has three. These counts inform synthetic presentation fixtures only; UI
code derives every card and count from service data. No USB access, device
reports, input streams, settings controls, dependencies or vendor behaviour are
added. Native rendering alone does not establish hardware capabilities.

Validate the two-card/eight-interface presentation, identical-product distinct
connections, unresolved interfaces, escaped text, details interaction and cached
failure state through real egui frames. Keep the existing Home/setup regressions.
Root owns the final workspace formatting, strict Clippy and test run; this lane
runs focused regressions with the shared Cargo slot coordinated.
