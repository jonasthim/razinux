# Wired Naga Pro lighting startup

The fixed-colour wired Naga Pro Breathing preview now starts with the
fade observed in Synapse's Basic engine. The device receives one black
frame before the palette starts. Each subsequent frame uses the next
palette colour while the engine advances opacity. The last tick of the
75-frame startup interval uses full opacity.

## Recovered reference

REA 6.7.0 used Ghidra 12.1.4 to inspect
`RzLightingEngineApi_v4.0.55.0.dll`, SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.

| Address | Recovered behaviour | REA evidence |
| --- | --- | --- |
| `0x180051fc0` | Initialises the Basic renderer's transition with duration 3,000 ms. | `ev_0f06c9bc07fdf7470d33c8f9e9c9f4a78096f33a249fd4a4e383be2c9b29fa21` |
| `0x180052c50` | Converts the duration into an integer count at the engine frame interval. | `ev_af08a97ae09ff69fb3afa6354c9631ac9b1918f6543fff76164233edf626ad65` |
| `0x180052600` | Increments opacity at single precision and sets full opacity when the startup counter wraps. | `ev_632c68ec04d1fc9985d511dee93dc5c03a7ab0f57815b97925af5ec3c1d077ab` |
| `0x180052df0` | Advances transitions before compositing. It scales source opacity as a percentage and truncates the blended RGB channels. | `ev_8835f9a874ab58e1e8f8aa0a4e9480cfdf03cf310412490b3fe0778f97a4ae4f` |

## Native and Rust checks

The original DLL ran under Wine 11.23 with the pinned wired manifest,
without any real USB device or network interface. A four-millisecond
polling probe recorded the renderer's three-pixel output and the
monotonic timer. Two static colours confirmed all 75 startup samples of
the compositor at 25 frames per second. Repeated one- and two-colour
Breathing captures separately confirmed their first 75 samples. The
first palette tick is one opacity step into the transition, after the
initial black output. The RGB values agree with the recovered
single-precision calculation, including the final snap to full opacity.

The complete native captures contain 176 frames for one colour and
351 for two. Each includes the initial black and the full 175- or
350-frame palette cycle. The test covers the measured startup RGB
and the known steady palette separately. It aligns observed transitions
using the monotonic timer relative to the engine enable request.
Both full Breathing captures had less than 6 ms between polls.

The original JS row sender was replayed against all 527 captured events
through an inert USB bridge. Rust reproduced the full preview in the
Linux USB lab and restored the original mode, brightness and effects.
The guest verified the consecutive transaction bytes and reference report
contents. Its receiver and wrong-parent cases sent no reports.
The same startup transition was verified with random Breathing.
Host scheduling and physical output still need validation.
[Random-colour evidence](naga-random-breathing.md)

[Breathing palette evidence](naga-breathing-lighting.md) ·
[Wired frame transport](naga-lighting-frames.md)

The private evidence in `naga-lighting-startup.8vu2d9iT` records the
standalone probe, captures, REA projections and original sender replay.
The full single- and two-colour captures have SHA-256 values
`48ad4f497427009842dfce826a781ddec7ee323ce0086249f414ca317770efac`
and `4b7bdbe7bcd13da6da5116a1081fe4287b3b806b0f97e15ad8c0dd8c22282526`.
The original sender receipt has SHA-256
`1ee38b52250c8e2e617ed9b8d6d78812b7fe0aa2f24987f2e3c728d9d0807fc7`,
and the Linux guest receipt has SHA-256
`d1342f96e8b67d6f2edda27f89c46264de8773e06590d1574afcd65f3b6442b0`.
