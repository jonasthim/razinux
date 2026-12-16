# Wired Naga Pro lighting frame transport

The [Quick Effects trace](naga-quick-effects.md) follows the profile selection
through creation of a host effect. This checkpoint follows a rendered RGB
frame through the Windows native and JavaScript paths and verifies the
JavaScript format through Linux's USB stack in the lab.

## Recovered vendor paths

REA inspected Lighting Engine 0.0.353, build 2610290805, chunk
`main.501f0f6f.js` at SHA-256
`e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522`,
evidence `ev_16734fc6174372d9c2d3a8f667387ab2b083b82c940b4bb4e6b0ced5ebeef332`.
The pinned AppEngine ASAR version 4.0.896, SHA-256
`e7a524aca1771251ca4f851441a97cac1c33929891b291ed34deb7adfc1831ec`,
was analysed again for this path. REA evidence is
`ev_2969b42c6527e6f07030e59b66f899fc14fb0335359753a4cb1db09ca600228f`.
The two selected JavaScript files are inside the ASAR. Runtime selection
of the native path remains to be confirmed on the wired reference.

| Code | Source range or address | Recovered behaviour |
| --- | --- | --- |
| Lighting Engine `processEvent` | [300951,302184) | Finds the registered device by engine handle. A RenderFrame event can reach `setChromaFrameLightingEngine` when lighting is on. |
| Lighting Engine `setChromaFrameLightingEngine` and row encoder | [541107,542364), [1087949,1088549) | In custom-frame mode, slices RGB into rows and sends each row with profile 0, the event's region, its row index, and inclusive start and end columns. |
| Lighting Engine batch wrapper | [24734,26272) | Can wrap the same commands with a zero report-ID prefix, length records and a delay between rows. |
| AppEngine main and USB action | `electron/main.js` [56227,57065), `electron/UsbRzDeviceAction.js` [14442,17648) | Forwards the native driver's write callback to the AppEngine USB action. Batch writes pass the selected payload to `sendFeatureReportInBatch` with that device's lock held. |

REA and Ghidra 12.1.4 also inspected the archived
`lighting_driver_v1.9.14.0.dll`, SHA-256
`9b701a56c5ed0c1c30d26452fb5752ee328304a197f9a36cd3c51e0cd6a4de6b`.

| Native address | REA evidence | Recovered behaviour |
| --- | --- | --- |
| `0x180001510` and `0x180008680` | `ev_d6d81256fdc20f0197c39b080ad11fbff33d100aecc3675a57f3cb2b45ce71d1`, `ev_9263e2ac9889e85f654d79e2c8e54c51e2a4a6329e499f7fda9c1bea06b4593f` | `HandleLightingCallback` accepts a string. The router handles event and payload envelopes as well as arrays. |
| `0x18000dff0` and `0x18000e250` | `ev_1026c67bcdac21f8ac60cc9c408233737297c6a4f9af5d8ad52067054acb913c`, `ev_9e0a02fbfee97d409d4b673fa2f883eb17e4401cfa549ce45af895d89e405313` | Dispatches event ID 2 into the RGB-frame path. Reads the engine device handle, region, row and column counts and frame bytes. |
| `0x18000f4d0` | `ev_d10f25fc98e70649a1c646ecd0d2ee8c05fc4b2079d7af762f3b56b140a24a17` | Selects the registered protocol handler and invokes it with the native batch writer or the direct writer. |
| `0x18007feb0` and `0x18007fc30` | `ev_99776e456dc913ab5eccbcc84739c1c99b83c03b4008584e4e0dfb181e44eac0`, `ev_2257d8c3ee6cb61efa51174e70f8a065a8428ce5e2b25b54ed303f8b95ea8428` | The `Rzp25NewChroma` translator builds class `0f`, command `03` row reports and finalises the XOR before calling the writer with 91 bytes including the report ID. |

The PE registration links the `rzDevice25` string at `0x1800b3700` to
the constructor at `0x18002edd0` and the `Rzp25NewChroma` vtable at
`0x1800b3968`. The archived native translator starts its counter at 1
and packs the low five counter bits with interface bits. The JavaScript
encoder starts at 0 and wraps after 30. This difference is from static
analysis. The lab encoder below follows the measured JavaScript path.

## Renderer and USB lab results

Chromium 158.0.8127.107 executed the pinned renderer, dispatcher, batching
and frame encoders with an inert AppEngine USB bridge. Batched and
unbatched output matched byte for byte after removing the batch records.
A short result from the unbatched bridge still led to renderer-level
success. That success gives no confirmation of device state.

The wired manifest's default layout assigns render regions 1, 4 and 17
to device columns 0, 1 and 2, respectively. Using distinct fixture colours,
the renderer emitted one aggregate report with class `0f`, command `03`,
and the 14-byte payload below. Bytes are hexadecimal.

```text
00 00 00 00 02 12 34 56 78 9a bc de f0 42
```

The first five bytes are profile, region, row, start column and end column.
The rest are RGB triples in device-column order. The manifest's
render-region assignment does not establish a mapping from render region
17 to firmware region 5 or to a physical light.

Commit `bb3be88` implements this row format behind the existing
`naga-lighting-write-lab` feature. The encoder validates complete rows,
the packet size and the range of row indices before issuing transaction IDs.
The width and height limits follow the report and index sizes. They are
Razinux validation rules.

An ordinary-user Rust client ran in a QEMU guest with Linux 6.18.67,
`dummy_hcd`, USB Raw Gadget, the Linux HID driver and the same hidapi backend
used by Razinux. The gadget replayed the measured 94-byte wired Naga
descriptor, SHA-256
`7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.
The gadget observed four 90-byte SET_REPORT bodies and matched them against
the renderer's bytes. These covered the wired aggregate, two synthetic rows
and the maximum-size payload. The guest removed its HID node after the run.
This result verifies report framing and Linux USB delivery to the simulated
device. Physical colour, actual native batches and device restoration remain
unverified. The [static preview lab](naga-static-preview.md) exercises the
mode and cleanup transaction around this encoder.

Private evidence in `naga-wired-lighting-frame-current` includes the renderer
receipt, SHA-256 `c0ac8cd1db53be065940aba07d84d54d67c2c139dac53229437699998010be73`,
and the source-bound USB acceptance receipt, SHA-256
`4249c84342ca2a94d8d3dd06d7bb876dc8685e05586a4264af6a2ac9a8ddee76`.

## Native renderer to Linux USB

A Wine 11.23 reference probe loaded the pinned unmodified
`RzLightingEngineApi_v4.0.55.0.dll`, SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.
It ran in a private Linux namespace with network access and real HID nodes
absent. It registered the wired manifest's virtual device through action 1,
created a Basic engine at the Quick Effects path's 25 fps, added the device,
created the effect with the recorded settings and enabled the engine
globally. Action 49 used device handle zero, as the pinned Quick Effects
wrapper does. Enabling only the device returned success in the initial
probe while the frame query still failed. The working probe polled the
DLL's event queue and also queried the final frame with action 52.

The bridge signatures, Basic engine creation, device attachment and engine
enable are in the pinned Engine chunk at [297058,297590), [1418030,1418650),
[1421740,1422675) and [1419594,1419929). REA 6.7.0 and Ghidra 12.1.4
recovered the DLL counterparts.

| Action | Native address | REA evidence |
| --- | --- | --- |
| Register device (1) | `0x180020300` | `ev_6ae4a96a7a59c4b3676211657146f916eaa19b1b44a442c452c66478f88618c1` |
| Create engine (3) | `0x180020e10` | `ev_e4b92a64e30f6d70f0183ba9531290b9a26c3ae0938fee5fe81f6dd8615c2590` |
| Enable engine (49) | `0x180024cd0` | `ev_6f2494bf137de93a250f10a8124ce159c721456c33bff76b7178e1d124a92ce6` |
| Query current frame (52) | `0x180024f80` | `ev_26cbdf0916563bfebcb1fe2c5e324594022631361d31c5e02bcfc08bc6dfee9c` |

Both runs reported a 7-row by 5-column engine layout and 1-row by
3-column RGB frame events for the wired virtual device. Tidal received
centre column 2 and row 3, derived from the native dimension replies
using the pinned product's make-effect rule.

| Selection | Observed frames per run | Result |
| --- | ---: | --- |
| Static | 120 | All three pixels rose to RGB `24 68 AC` after about 2.93–2.97 seconds from engine enable, then held that exact value. Timestamps record polling, with a requested 40 ms interval. |
| Breathing | 720 | Brightness and colour varied while all three pixels matched within each frame. |
| Spectrum | 1,000 | The RGB values cycled together across all three pixels. |
| Reactive | 100 | Idle output stayed black. The probe supplied no input event. |
| Tidal | 180 | The colours varied across the three pixel positions in both runs. |
| Audio | — | The DLL faulted under Wine during effect creation in the no-audio test environment. There is no captured Audio rendering result. |

Chromium then passed 40 captured native frames through the pinned
JavaScript event dispatcher and row sender. The inert USB bridge observed
identical batched and unbatched report bodies. The reports retained pixel
order and advanced the transaction counter from 30 to 0 at the recovered
wrap point. The Rust fixture is
`crates/razinux-protocol/tests/fixtures/naga-wired-native-render-rows.json`,
SHA-256 `83df58b3180bb642474c7e5b7e5b993bfb36e2787c6378805e85af86d58242fb`.
The frame test compares all 40 full reports through one Rust encoder and
runs in CI with the lighting lab feature.

Two disposable Linux 6.18.67 QEMU guests repeated the same batch of 40
writes through hidapi, `usbhid`, `dummy_hcd` and USB Raw Gadget as UID
1000. Their isolated gadgets matched the expected reports byte for byte
and removed their HID nodes at shutdown. The scoped evidence receipt in
`naga-native-renderer.d1s7D2nf` is SHA-256
`314ecf6b3f9a6a4c755a34c77dbd201a222a0c14e4a0ddbbf8e046bf23552a40`.
Physical colour, Reactive response to input, Audio rendering, and the
native driver's real Windows dispatch and timing remain open.
The [Spectrum follow-up](naga-spectrum-lighting.md) verifies the complete
palette cycle, its wrap and the Rust USB preview in isolation.
The [Tidal follow-up](naga-tidal-lighting.md) verifies the fixed-colour wave
in both directions and the Rust USB preview.

## Naga Pro USB receiver

Lighting Engine 0.0.353, build 2610290805, loads the manifest-selected
`rzDevice25DualLinkMouse` class from `8508.1f1879e5.chunk.js`. The main chunk
maps the class to module 8508 at UTF-16 offset 667320 and pins that chunk
filename at offset 1601526. The chunk SHA-256 is
`687b1ab6f1e5faebbbb2879cb619d8fac85a51cc29cb5194d307e38f79459c34`.
REA 6.7.0 parsed the chunk with evidence ID
`ev_4fd3a9edd77805b10eb2e033c57770173238440aaec4d432b052c5655e205517`.
The [receiver manifest](naga-quick-effects.md#reference-identities) selects
product 144 and USB interface 0. Its LED configuration matches the wired
manifest apart from the product ID. Installed-app loading of this receiver
chunk still requires direct observation.

The receiver class in [631,8838) extends the main chunk's module 4001
[503986,555058). The receiver `sendCommand` [5615,8837) uses the base report
encoder and sets the high transaction bit only when the main chunk's helper
[476874,477027) classifies a scan or pairing command. The mode and Chroma
commands fall outside those two cases. Both manifests define Spectrum
Cycling as the exit effect. The shared `configureDevicesDefaultData`
[870364,872584) includes the receiver class in the mode-reset allowlist.
The main chunk and manifest hashes are in the linked reference identities.

Sandboxed Chromium 159.0.8154.58 executed the pinned receiver subclass, mode
and effect setters, row sender and default-report builders with an inert
Electron bridge. The replay used receiver manifest 144, synthetic USB
acknowledgements and a supplied RGB row. It covered a direct send, a mutex
send and a mutex send with the RGB row batched. The addressed product was
144 on interface 0 in all three cases. Removing the batch wrapper yielded
the same report body for all paths. The transaction counter advanced through
29, 30, 0 and 1 without setting the pairing bit. Payloads are hexadecimal.

| Operation | Report | Payload |
| --- | --- | --- |
| Enter software mode | `00:04` | `03 00` |
| Arm custom frames | `0f:02` | `00 00 08 00 00 00` |
| Send one Static row | `0f:03` | `00 00 00 00 02 24 68 ac 24 68 ac 24 68 ac` |
| Return to normal mode | `00:04` | `00 00` |
| Reference exit fallback | `0f:02` | `01 00 03 00 00 00` |

The Rust preview test compares each full report body through the normal
preview function in memory after aligning the transaction bytes. It covers
mode entry, custom frame setup, the row itself and the mode reset. The
Spectrum fallback is a stored setting write and remains outside Razinux's
preview cleanup, which confirms the original observed state instead.

The physically attached `1532:0090` receiver reported an inactive mouse
link (`0`) on Linux with the mouse connected by USB cable. That read-only
check leaves receiver firmware mode entry, effect readback over an active
link, visible output and restoration unverified. The wired USB lab preview
remains the only preview target. The next receiver check is the prepared
[active-link effect readback](naga-effects.md#receiver-effect-query-replay),
which checks the linked mouse identity and USB generation before and after the
reads. This is needed to verify the baseline and restoration across a preview.

| Receipt | SHA-256 |
| --- | --- |
| Receiver replay, Static | `1c58fe9d7aace6ab0849ffb0a5a29aea9103bc9b52aeda12b688633d95e5cd2d` |
| Receiver replay, distinct RGB columns | `52fa593f5ad1d6aa09f36182bd7de794bd7973910c3aeaf401c9f0c0cbf8a21f` |
| Rust reference fixture | `11038a607d7ef664a618d95957b015c3bc8302a1624f45f12106293d52f6eee5` |
| Physical receiver link readout | `00c6073ca6fe98a951f26fe5b6a5e1d5176fee45e97a998216a24bf40d40f816` |

The reference receipts are retained privately in `naga-receiver-engine.rBx4dLaX`.
