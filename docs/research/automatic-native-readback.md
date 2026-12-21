# Automatic native device readback

The automatic scheduler reuses the established native read-only transactions
in [Naga status](naga-read-state.md), [button assignments](naga-button-assignment.md),
[polling](naga-polling.md), [lighting](naga-lighting.md), [effects](naga-effects.md),
and [Viper Mini DPI](viper-mini-dpi.md). Those studies retain the original
reference artifact hashes, REA evidence and Linux observations for the
existing supported read contracts. This change alters desktop scheduling
and presentation.

Gear queues one performance read per currently eligible observed USB
connection, serialising it with receiver-link, identity and firmware
queries. Gear shows a concise active-settings summary and retains the full stage bank for the device Performance page. Unexpected raw stage identifiers are summarised as a reported stage count. Results are retained separately per connection handle and
discarded when the corresponding observation is absent or receiver link
no longer eligible. A confirmed unique wired-and-receiver pair uses the
wired connection for the Gear performance summary. Rescan refreshes
the cache. A read failure is displayed and can be retried by rescan or
opening the device page.

Opening Performance, Buttons, Lighting or Device automatically requests
the supported readouts for that connection. Each individual page read is
attempted once per page visit, with all operations kept within the existing
resident admission and read locks. Optional Refresh controls remain for
an explicit recheck after an external change or failed read. Existing
sideplate monitoring still runs while focused. The keyboard laboratory
Keys page also begins its existing assignment read automatically.

The isolated GUI tests exercise both recorded mouse families, automatic
receiver firmware, page loading, sideplate monitoring, disconnect
invalidation and existing explicit setting application. They use inert
providers and send no hardware reports. A new multi-device regression
checks that both attached eligible mice are read once without any
click and are reread on Rescan. Physical support continues to depend on
the specific model and transport evidence above.
