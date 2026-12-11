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
