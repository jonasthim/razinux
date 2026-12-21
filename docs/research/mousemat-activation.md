# Mouse mat host lighting activation and catalogue default exit

The original Lighting Engine `main.501f0f6f.js` (build 2610290805,
SHA-256 `e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522`)
was pinned in the [host lighting investigation](mousemat-native-lighting-frames.md).
REA 6.7.0's built-in JavaScript analyzer recovered the activation projection
as evidence `ev_e4e5b5515ddf90027cbc14839776ccca1f8c8f8baa38bc415009b185d8697004`.
The Node and host readiness checks succeeded. The wide doctor also reports
unavailable unrelated native analysis providers. The JavaScript analyzer
completed successfully without requiring those providers.

The exact original source includes device mode helper module 9935, Chroma
helper module 6411, constants modules 3966, 2968 and 5668 and base class
4001. The legacy frame helper is in module 5396 and the original lazy
legacy device class. The isolated replay executed the original provider
methods `setDeviceMode` and `setChromaEffectCommon`, including the common
send-report encoder and the conditional mode comparison. The USB sink was
replaced with an inert recorder and its mode response was synthetic.

For each of the seven layouts, two runs started with mode 0 or mode 3.
The first request reads mode with header `[2, 0, 0x84]`. The original
setter compares the reported mode and only emits header `[2, 0, 4]`
with payload `[3, 0]` if the device reports a different mode. After that
check, the legacy Firefly receives the LED effect report with payload
`[5, 0]`, header `[2, 3, 10]`. The six Chroma classes receive header
`[6, 15, 2]`, payload `[0, 0, 8, 0, 0, 0]`. All replayed packets use the
original transaction counter, 90-byte report body, interface zero and
report ID zero. The Rust frame builder reuses the legacy activation
encoding for the per-row report that the original sender emits.

The original `configureDevicesDefaultData` builder was separately replayed
with the pinned manifest for each model and initial transaction 8. The six
Chroma class devices each emitted the mode-zero report followed by a
profile 1, region 0 effect. The default is Spectrum (3) on five of the
models, while the Strider specifies Wave (4), flags 1 and rate 40. The
legacy Firefly class is absent from the reference builder's default-device
class list, and produced no packet from this path. This result cannot
establish other shutdown behaviour or restoration of a specific prior
hardware state.

The Rust tests compare the full original report bodies in both activation
paths and in the default-exit path. They wrap captured inert read data in
synthetic correlated responses to test validation of report length,
checksum, command and transaction correlation, status and two-byte payload.
These are report contracts, without a physical mouse mat connection.

- Exact source projection SHA-256 `07102f167559213038988094228721de53e4d6ba790c6132ba134e83e5269b99`.
- REA evidence receipt SHA-256 `682e05565382dd51acddcc848d99571ce650e7abdb83b35147c2c19f353dc541`.
- Activation runtime replay SHA-256 `e9b3a8126355d6d8163dcb4e41d46cb248ccf219e01275357c9d5df63f96bfa7`.
- Default-exit runtime replay SHA-256 `fe3f0ac5f5b968c6d61efe671bfea5624002d81312aeb50fb040e9cb24381ad1`.
- Rust report fixture SHA-256 `27315b968088e9ebf7e7d608af341e19024550836958b32e15dd330cdca31425`.
