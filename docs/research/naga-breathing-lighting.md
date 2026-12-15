# Wired Naga Pro Breathing in the USB lab

## Synapse settings and native renderer

The pinned Synapse 4 Lighting Engine 0.0.353, build 2610290805, uses
`main.501f0f6f.js` at SHA-256
`e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522`.
Its UI converter and effect wrapper map saved Breathing to native effect 5.
The wrapper's end-exclusive UTF-16 range `[409481,413663)` defines the
fixed gradient stops. The [quick-effect acquisition](naga-quick-effects.md)
records the renderer and wired manifest pins.

An isolated Chromium replay ran the pinned settings converter, effect
wrapper and native-call marshaling. One colour produced a 7,000 ms cycle.
Two colours produced a 14,000 ms cycle. With one blank colour, either
saved position produced the same single-colour native settings. Random
colour requested a 7,000 ms cycle, native mode 1 and an empty colour
stop list. The calls used synthetic profile data and an inert USB bridge.

REA 6.7.0 used Ghidra 12.1.4 to inspect the pinned native
`RzLightingEngineApi_v4.0.55.0.dll`, SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.

| Address | Recovered behaviour | REA evidence |
| --- | --- | --- |
| `0x180051200` | Selects the Breathing constructor for effect 5. | `ev_6d00f7079109a54f8663f043f0aa4641eb9bcdd9ddafce64f653e51fb247ffd3` |
| `0x1800651c0` | Sizes the gradient table from the requested duration and frame rate. Random mode builds a different palette. | `ev_c0d12ed3f93334acd9a3a7866dba15ebd6ffd94dcc6715fe0a3b33f35f000d22` |
| `0x1800692e0` | Converts stop percentages to table indices and accumulates each channel at single precision. | `ev_f18b7ff4bbef9cd1d8d8fb72be1ee3247447be9226122be681fe3148c450703f` |
| `0x180065570` | Writes the current table entry across the frame and advances the index modulo the period. | `ev_68af1396b9a13a699e39ddeefb11a0911e780d6df2d60bc53d0b0e04a613e95f` |

## Fixed-colour cycle measurements

Wine 11.23 ran the unmodified DLL with no physical USB or network
interfaces. The probe registered the pinned wired Naga Pro manifest and
created a Basic engine at 25 frames per second. It captured 175
steady-state frames for colour `#b705f1`, then repeated the capture.
The two extracted cycles agreed on every RGB byte.

The two-colour probe used `#b705f1` and `#2bd752`. Polling every 8 ms
made the colour transitions visible. The accepted repeat capture
contains an entire steady cycle between two first-colour rise edges.
The longest deviation of a measured colour run from an integer frame
count was 0.194 frames. Rotating that 350-frame sample to the start of
the palette yielded the tested cycle. Another capture retained a late
transition followed by a short interval, so it was excluded from the
duration reconstruction. Startup frames visibly blend and are outside the
steady cycle comparison.

The Rust lab rebuilds these two fixed palettes instead of replaying a
stored RGB sequence. It sends one cycle through the shared lighting
preview transaction. The renderer reuses the measured gradient rounding,
and the transport holds each row for 40 ms, returns to mode 0/0 and checks
the original brightness and effect observations.

The original Synapse row sender produced 525 reports from the two
measured cycles through an inert USB bridge. Two isolated Linux
6.18.67 USB guests verify the same row bodies through Rust and the
simulated wired HID device. The guest checks transaction ordering,
cleanup, and baseline restoration. Its receiver and wrong-parent
controls exercise admission without sending a report.

The startup compositor was subsequently verified from the initial black
frame through the complete fixed-colour cycles. The random colour sequence
was also verified in the USB lab. Production scheduling and physical output
still need validation. [Startup evidence](naga-lighting-startup.md) ·
[Random-colour evidence](naga-random-breathing.md)

[Fixed-colour regression](../../crates/razinux-protocol/tests/fixtures/naga-wired-breathing-cycles.json) ·
[Wired frame transport](naga-lighting-frames.md)

The retained evidence in `naga-breathing-renderer.pwBLKovB` includes the
settings replay SHA-256
`fe862f690278385022eefbd8cfea0c8c89290c6f7d2f7499c4f82b30b885c070`,
the accepted paired capture SHA-256
`19cb8a0f22fb08338d19f00084200a209a6588d60ac60c899f1c59cbbe7af221`,
the original row replay SHA-256
`95948c1c1149750810fe9f5537a668f3ab25f5b92a79cfd8471ae2d7355ce9e4`,
and the Linux guest receipt SHA-256
`c4c19efca81b0358d02b89271b2e6c00a97e1173d80598b893824a986d0d4173`.
