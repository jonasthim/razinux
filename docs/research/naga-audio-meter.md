# Wired Naga Pro Audio Meter rendering

The Synapse native renderer uses a Windows endpoint peak to drive the Audio
Meter effect. The Rust lab renders the steady-state uniform effect from those
normalised peaks. A controlled endpoint fixture measured the renderer's
envelope, gradient and frame data. Windows and Linux endpoint peak equivalence,
startup blending, audio source routing and physical output remain open.

## Recovered reference

REA 6.7.0 used Ghidra 12.1.4 to inspect
`RzLightingEngineApi_v4.0.55.0.dll`, SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.

| Address | Recovered behaviour | REA evidence |
| --- | --- | --- |
| `0x180086250` | Instantiates the Windows multimedia device enumerator through COM. | `ev_cee58d855880ea171376f11a1fb6b1f7701b95e381b7173e1a90f8c08feb856d` |
| `0x18005f0b0` | Activates the endpoint meter and initialises a 1,025-entry gradient and decay step. | `ev_ee988117a75f831e69936ebb36b9e011252b6292a03bf8c2c857c1ca8e7b7b1a` |
| `0x18005f3e0` | Reads the peak and scales it into a 0–1024 level. In uniform mode it uses one gradient colour for the grid and reduces the held level after rendering. | `ev_e5fbd577e7aec228de407dc76e118b5b45c5d465b3d975541843bb302fd601d7` |
| `0x1800692e0` | Builds the gradient by mapping each stop to a table index and interpolating each channel independently. | `ev_f18b7ff4bbef9cd1d8d8fb72be1ee3247447be9226122be681fe3148c450703f` |

The GUID at `0x1801ac258` is `c02216f6-8c67-4b5b-9d00-d008e73e0064`.
This is the interface Wine reported as unsupported when the renderer called
`IMMDevice::Activate`. The constructor passes the requested mode to
`GetDefaultAudioEndpoint`. The uniform configurations below selected the
default console output endpoint. No microphone or host playback was captured.

## Runtime observations

Wine 11.23 ran in a private prefix and process, filesystem and network
namespaces. A single isolated, virtual 48 kHz stereo output exposed only its
monitor. An independent WASAPI loopback probe read 250 packets and measured
0.250000 peak from a synthetic tone. That probe established virtual audio
routing. The unmodified Synapse DLL returned `0x80004002` when Wine declined
the separate endpoint meter interface.

A private COM fixture supplied exactly the requested meter interface and
returned a known peak on each `GetPeakValue` call. It used the real native DLL
and an extracted wired Naga Pro manifest for initialisation and rendering.
All renderer actions completed. No USB, hidraw or ALSA device was mounted.
Each input moved through silence, 0.05, 0.25, silence, 0.50, silence, 1.0 and
silence. Both configurations used uniform mode, disabled automatic boost and
disabled flow.

| Case | Gradient stops (RGB) | Gain | Decay | Matching ticks present in both captures |
| --- | --- | --- | --- | --- |
| Step | 0% `#00ff00`, 50% `#ffff00`, 100% `#ff0000` | 1 | 1,000 ms | 215 |
| Fast | 0% `#0040ff`, 25% `#8000ff`, 100% `#ffffff` | 2 | 500 ms | 197 |

The first run also showed a gradual startup blend on the low plateau. The
fixture compares tick 75 and later at 25 frames per second. It omits polls within
1.5 ms of an endpoint sample to avoid attributing a previous frame to the
new sample. These filters select steady renderer observations. They provide no
measurement of operating-system audio latency or the startup blend.

Private capture directory `naga-audio-meter.kKzW4yOX` contains the sandbox
procedure, endpoint and native logs, and the original frame-sender replay.
The trace demonstrating Wine's rejection has SHA-256
`a051d41e6453eff49c451e3536fd4d9f9fb7acbce045810e94dfb0fbaf3f2d3c`.
The frame-sender replay receipt has SHA-256
`520fd910f6b9d846ba6cd9c02d0370dc093db631aad2e26907b359e46d951ad6`.

## Independent Rust check

The model holds the larger of the scaled current peak and the decayed previous
level. At the observed 25 frames per second it draws one colour, then
decrements the accumulator. The three-stop palette, gain and decay are
inputs. The fixture verifies 412 RGB outputs against the captures. The pinned
JavaScript row sender independently converted 24 selected three-pixel events
to 90-byte wired reports through an inert USB bridge. Rust matches every byte
of those reports, including the checksum and transaction counter. No real
device received a report.

```sh
cargo test --locked -p razinux-protocol --features naga-lighting-write-lab --test naga_audio_meter
```

[Frame fixture](../../crates/razinux-protocol/tests/fixtures/naga-audio-meter.json) ·
[Quick Effects acquisition and scope](naga-quick-effects.md) ·
[Wired frame transport](naga-lighting-frames.md)
