# Wired Naga Pro Spectrum preview

The isolated Linux preview plays complete Spectrum cycles from the wired
Naga Pro's Quick Effects palette. It sends a startup black frame, applies
the Basic engine fade and verifies the original lighting observations at
the end. Device writes remain scoped to the dummy USB lab.

## Reference and measured behaviour

The pinned Synapse 4 Lighting Engine 0.0.353, build 2610290805, emits native
effect 4 with these ten stops at percentages 0, 18, 28, 35, 42, 49, 52, 64,
77 and 100. Its action 33 request uses a duration of 37,740 ms, zero pause and
unlimited cycles. The original Chrome replay retained the same effect
parameters in the native API call. [Quick Effects reference](naga-quick-effects.md#offline-runtime-findings)

REA 6.7.0 used Ghidra 12.1.4 on `RzLightingEngineApi_v4.0.55.0.dll`,
SHA-256 `cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.
The effect constructor at `0x180061dc0` binds the Spectrum renderer.
The initialiser at `0x180061e90` divides the duration by the frame interval,
allocates the palette, then constructs it with the same gradient routine
used by Breathing. The renderer at `0x180062130` fills every pixel with
one palette entry and wraps the index. The evidence IDs are
`ev_d2db190d6fc374c1259634121739ac6f5ddb451ad21d7a9a4c2835bd796f76ec`,
`ev_3e141275c3d80ca609a2bc6fb0f4d5bfefa6efd6e5fb42006129394a5ee614b0` and
`ev_6f500a8dbac317c2bfe5d87baab4f11b4332973c06bf60367f8acca6551223ac`.
[Basic engine startup evidence](naga-lighting-startup.md#recovered-reference)

Two isolated Wine captures ran the unmodified DLL against the pinned
wired manifest at 25 frames per second. The renderer advanced through
943 entries before wrapping. The first capture supplied the frame positions.
The repeat reproduced the ordered RGB transitions across the same boundary.
The repeat began after the initial black sample. The initial black frame,
full cycle and 32 ticks after wrap form a 976-frame fixture. The retained
capture receipt records both trace hashes, timing and polling gaps.
[Measured Spectrum fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-spectrum.json)

## Linux replay

The Rust protocol test checks the entire 976-frame fixture and confirms the
steady palette repeats across both requested cycles. The original JavaScript
row sender replay matched all 976 observed frames in its batched and
unbatched paths. Two isolated Linux USB guests exercised a complete
943-frame cycle and the startup black frame through the Rust HID session.
Each matched all 944 frame bodies and all consecutive transaction bytes,
then verified the original mode, brightness and effects. The receiver and
wrong-parent guests sent zero feature requests.

Private evidence includes the native capture receipt SHA-256
`5f3ed5801c599daf76a01d3720d6e454532c872917183dca36309fb19ed39651`, the JavaScript row replay SHA-256
`8e9a00df33b94548db41b8b91d570afdf260840510f1be08a20a230696e5f837` and the USB acceptance SHA-256
`cdf0bfd847b262e11cb55d4d6aa7db77de392bb66e3c748641b29e11a3e42503`. Physical light output, timing and
restoration remain unverified.
