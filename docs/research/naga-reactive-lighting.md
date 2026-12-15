# Wired Naga Pro Reactive lighting in the USB lab

## Reference input path

The pinned Synapse 4 Lighting Engine 0.0.353, build 2610290805, uses
`main.501f0f6f.js` at SHA-256
`e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522`.
The original AppEngine ASAR 4.0.896 contains the Windows mapping wrapper
`electron/modules/mapping_engine/win/index.js` at SHA-256
`32b0dab3a1a83a970b2501608d53c6544cab0c9a2b47054d7bd9a660fe4133c0`.
The [wired frame trace](naga-lighting-frames.md) records the manifest pin
and engine/device registration. Source ranges below are end-exclusive
UTF-16 offsets.

| Reference path | Range | Role |
| --- | --- | --- |
| AppEngine mapping callback | [93997,94884) | Forwards input notifications to a subscribed renderer for the identified USB container. |
| Lighting Engine notification and device routing | [972413,972759), [830188,831427) | Decodes input, finds the registered device instance and forwards the event of an accepted type. |
| Lighting Engine input bridge and FFI wrapper | [875284,875908), [312146,312402), [302989,303317) | Resolves the engine's device handle and serializes action 61445 with `InputData`. |
| Lighting Engine synthetic mouse input and duration selection | [176448,176505), [1070464,1070573) | Provides the fixture's mouse press shape and maps the three saved duration choices. |

Two isolated Chromium replays ran these original functions with a
synthetic wired Naga notification. It reached the native API as
action 61445 with `type: "mouse"` and ID 1. An unknown container,
unregistered device, unsubscribed renderer, wrong notification kind and
gamepad input all produced no native request. The input fixture
represents the vendor's synthetic notification. A physical mouse press
and the Windows input hook were outside the replay.

REA 6.7.0 and Ghidra 12.1.4 inspected the pinned
`RzLightingEngineApi_v4.0.55.0.dll`, SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.

| Native action | Address | REA evidence |
| --- | --- | --- |
| Receive device input (61445) | `0x180027d60` | `ev_445a4125170bb247018525ccd033e850abff35d65b65a33c0f746ddb41ed2c84` |
| Build Reactive effect (33, effect 3) | `0x180021ac0` | `ev_8de32b791fdf93637d41d842702ceb0f7b70810797921307fd7471ebf8f34805` |

The mouse input branch uses the `id` bit mask. IDs 1 and 2 reach
the same input index with different press/release states. In the
isolated native probe, ID 1 produced a pulse and ID 2 alone produced
no colour. The same calls to a foreign device handle returned
`0x80004005` and produced no colour.

## Native pulse and Rust playback

The Chromium settings replay produced native durations of 500, 1500
and 2000 ms. The unmodified native engine DLL under Wine 11.23
rendered a virtual wired Naga at 25 fps with networking and physical
input absent. The native probe first waited for an idle black frame,
then sent the press and a release five polls later. In all three
duration trials, the first visible frame used the selected RGB colour
at each of the three positions. It then faded each channel to zero.
Both RGB fixtures `#2468AC` and `#B705F1` matched integer channel
scaling by the remaining frame steps, rounded down, for every observed
frame.

| Saved duration | Native effect parameter | Fade steps to black | Captured pulse rows including black |
| --- | ---: | ---: | ---: |
| Short | 500 ms | 11 | 12 |
| Medium | 1500 ms | 36 | 37 |
| Long | 2000 ms | 49 | 50 |

The Rust USB lab plays the already-triggered pulse through the shared
preview transaction. It retains the pinned connection, enters software
mode, sends each aggregate row with a 40 ms hold, returns to mode 0/0
and checks the original brightness and effect observations. A short
frame write stops the pulse and still attempts cleanup. The 25 fps
fixture defines this lab playback scope. Production input monitoring,
host scheduling and physical output remain open.

The original Synapse row sender produced 99 byte-level reference
reports from the three captured pulses. Three disposable QEMU Linux
6.18.67 guests matched each report through the Rust feature-report path
as UID 1000, with row counters aligned to the Linux session's preceding
state reads. The guests used the measured wired HID descriptor,
`usbhid`, hidapi, `dummy_hcd` and USB Raw Gadget. Each success
confirmed the original state after reset and removed the HID node.
Wrong-parent and receiver guests sent no feature reports.

The Rust fixture is
`crates/razinux-protocol/tests/fixtures/naga-wired-reactive-pulses.json`,
SHA-256 `2a0be952d85cc672670fb77ddefa976d6a038d6ba0ec2a0200bc28f1325cabd7`.
The private evidence in `naga-reactive-input.0D7dDm0D` includes the
input replay, SHA-256
`1f942d9d79193f035c0074f7d512205618990bf3213562e77fe2f15816d2b7d1`,
the duration replay, SHA-256
`b793d15fb297de6e01f00d7b37b4d0502189bb0a991cc85d11c21de44a589977`,
the row replay, SHA-256
`372e3358d2c3453133eeff2622498abe450db5272d3c32f4a2d9a2faed681b51`,
and combined acceptance receipt, SHA-256
`3d5b84489161f798c4a5624fb7cac3e6cc33645e16650fc362665fe3f3100dfd`.
