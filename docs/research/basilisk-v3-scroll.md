# Basilisk V3 wheel mode, acceleration and Smart Reel

The reference is the Basilisk V3 Synapse 4 middleware `0.0.14`, build
`2610140936`, product 153. The startup registers `rzDevice25`. The mouse
factory declares control interface 03 and a stored scroll wheel capability.
Its saved defaults are Tactile mode, acceleration off and Smart Reel off.
These are middleware defaults. Factory firmware defaults remain unmeasured.
[Razer's product manifest](https://apps.razer.com/synapse/products/153/mw/manifest.json)

REA 6.7.0 recorded the selected original bodies in
`ev_aa9f40eff2f220706fae0b8a0a14488832262880555eb429e8bf4352661551fe`.
The following ranges are UTF-16 code units with exclusive ends.

| Original artifact and SHA-256 | Function and range |
| --- | --- |
| `main.13212a9fcf9f63d3e397.js` · `bd9378b78754c01c45d0065baa7a7c99e671bfeddafdfdb54f49c70930df00b3` | Product factory 20783 [219607,233523) and feature registration [247996,248492) |
| `763.a34404889c2c905e8256.js` · `cb256717fc70f4df0db691d4ef7a620eff0fb300feb3d772f04ede26ab9b1d46` | Wired constructor in module 96204 [2267742,2267899) and protocol transport in 7755 [825605,830135) |
| Same chunk | Wheel mode methods in 7755 [887086,887817), acceleration methods [889644,890429) and Smart Reel methods [890429,891190) |
| Same chunk | Profile save and task creation in 25947. Acceleration [1647830,1648412), wheel mode [1648995,1649598), Smart Reel [1649598,1650299) and first matching saved slot [1678690,1678902) |
| Same chunk | Task execution in 96571. Slot selection [1842461,1842600), acceleration [1842600,1843477), Smart Reel [1844267,1845093) and wheel mode [1845842,1847048) |

## Offline renderer replay

Two fresh Chromium `159.0.8154.58` runs executed the original task makers,
selected task runners and protocol class. The harness supplied saved
profile and slot state, a scheduler that invoked the queued callbacks and
an inert bridge returning fixture feature replies. The browser was offline.
The installed Synapse UI and mouse firmware were outside the replay.

All three settings used interface 03, report ID 0 and command class `02`.
Requests and replies used 90-byte report bodies. The captured connect probe
included a separate report-ID prefix. Each setter used a slot selector and
value in the first two payload bytes.

| Setting | Get · Set | Declared payload size | Values exercised |
| --- | --- | ---: | --- |
| Wheel mode | `94` · `14` | 2 | `0` Tactile and `1` FreeSpin |
| Virtual scroll acceleration | `96` · `16` | 2 | `0` off and `1` on |
| Smart Reel auto-switch | `97` · `17` | 80 | `0` off and `1` on, with zero padding |

The task makers saved the requested profile settings before queuing the
write. With active slot 1, all three routes wrote slot 1. With active
slot 3, all three wrote slots 1 and 3. In a separate fixture with a second
saved slot carrying the same profile GUID, Smart Reel also wrote slot 4.
Wheel mode and acceleration stayed on 1 and 3. The unrelated slot 2 kept
its original values.

In the acknowledged-but-unchanged case, the stub echoed successful writes
and kept its stored settings. All three task results reported success. The
wheel mode task also dispatched the requested FreeSpin value. The harness
then issued fresh reads through the original getters, which still returned
Tactile and both options off. A successful task result alone cannot confirm
an applied setting.

The existing Rust protocol 2.5 encoder and reply decoder matched all four
connect requests and 76 paired report bodies. This included the transaction
sequence wrapping from 30 to 0 in the longest trace. The decoder also
accepted the same fixture replies with a zero report-ID prefix. The trace
establishes wire-format agreement with the replay.

| Private receipt | SHA-256 |
| --- | --- |
| Renderer replay | `4764a3f4421413a5640d775110ac74bf7ed3d625a17ff382924bc5acee0398c6` |
| Independent frame and provenance verification | `b28e3d2a435f6c7c4a0ceb700b5722d1aa7b9d712b3a71d189ce9309083d8d5b` |
| Rust frame comparison | `21ec4c9430750bbc500117d1baf5bdad0be91fb3315f9bd9da7b2f8f64df9386` |

Linux still needs a physical descriptor and firmware capture, a read-only
baseline on the control interface, and a measured edit and restore cycle.
That cycle should check which on-board slots change and measure actual
wheel behavior after readback and reconnect. Smart Reel threshold controls
and other wheel modes remain outside this capture.
