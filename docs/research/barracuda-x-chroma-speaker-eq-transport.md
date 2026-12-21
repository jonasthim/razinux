# Barracuda X Chroma firmware playback equaliser transport

The product 1396 middleware (version 0.0.1, build 2609301624) registers hardware playback EQ support with global device storage. Its current renderer uses a −6 to +6 dB ten-band configuration and disables preset customisation on the playback page. The startup hardware preset table maps Default, Game, Music, Movie and Custom to 0, 7, 8, 9 and 255, respectively, and uses group 1 for the standard bank.

The original Mxic protocol module methods and inherited BillieT2 framing were replayed with inert synthetic replies on both model routes, as recorded in the [sidetone transport investigation](barracuda-x-chroma-sidetone-transport.md). The firmware preset, group, enabled state and custom band queries and setters were exercised twice. The original setter encodes signed gain values with `Uint8Array`; the middleware getter decodes these using an `Int8Array` view. For example, −6 dB is byte 250. This differs from the sign-and-magnitude representation recovered for Valkyrie microphone bands.

The original firmware EQ operation was also exercised at the feature boundary with the current model flags. For Game, Music, Movie and Custom it invokes the mapped preset selector followed by the band setter. For Default (index zero) the original operation only invokes the band setter because its condition treats zero as false. The Rust codec reconstructs the individual operations independently and retains the observed signed readback. Its write-side gain bounds follow the current renderer configuration. Firmware EQ activation and application routing remain separate Linux device-validation tasks.

REA 6.7.0 recorded the original code projections in `ev_294ec6ee0bafc9e0d157bcd65ac6b7c53fb20192fa5e95e718915ddae5fd4db0`.

| Artifact | SHA-256 | Function or source ranges |
| --- | --- | --- |
| Current `ui-main.js` | `7e94cf712f4e3c66183611147d940fb6d1e0d1718c7706323b9cbcd7f0fa99de` | Band range [87248, 87286], active page props [5007735, 5007881] |
| `main.1bf7db68054f1dd4ae67.js` | `26824c8177d97b256adad2b010a59c3fe3dcb8a1cedc37f6245f6985b44fae86` | Model feature registration [2448852, 2449666], `setFWAudioEqualizer` [2300272, 2302568], signed gain conversion [2224918, 2225290] |
| `AudioMxicDevice.890e224dbb896c648c86.js` | `e781c071d5b8bfddffcc655ee51626181c10c483eb4b22cc0ea5a5fd0ca598fc` | Protocol module 35910 and EQ method bindings [6974, 7103], [7275, 7425] |
| `AudioBillieT2.5f410261bc260e9bcab6.js` | `8acbcb0904a60d85ad0e5b5772716088356a3c532b0435ac6327801d49eb3216` | Request framing [6357, 6800], response parser [7986, 9410] |

The Rust protocol crate replays all 40 exact reference request/response cases and both retryable busy cases. The signed getter conversion matches the original middleware output. There were zero physical USB operations in these tests.

| Evidence artifact | SHA-256 |
| --- | --- |
| `chroma-speaker-eq-packet-runtime.json` | `5f002c7ac6f20cbab674316d93d2b67879ac20bc99b328e9a28c3d0efc0e25c8` |
| `rea-chroma-speaker-eq-transport.json` | `0a1c554878ff2ba5067aa002bea7b9af787fe49d07d06d50ed2dee448e3d9af7` |
