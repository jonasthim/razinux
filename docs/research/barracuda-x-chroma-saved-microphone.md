# Barracuda X Chroma saved microphone controls

Barracuda X Chroma (product 1396, middleware 0.0.1, build 2609301624) declares a saved microphone volume of 86 with the microphone enabled and sidetone at 50 with sidetone disabled. Its current startup code selects the AudioMabelT3C device, system volume and mute, hardware sidetone and a global firmware equaliser. The current microphone page exposes volume and sidetone. Both ranges are 0–100 in increments of one. Muting the microphone disables the sidetone control. Setting sidetone to zero disables it, and microphone volume zero retains the enabled flag.

The current renderer components, callbacks, action reducers and model startup feature registrations were replayed twice in isolated Chromium. Nine events exercised mute, sidetone availability, the lower and upper range endpoints and subsequent edits. The legacy profile writer and exporter were then executed with the emitted events, saving volume 75 and sidetone 25 with both enabled. The original exporter kept the other profile fields.

REA 6.7.0 recorded the original code projections in `ev_074859936b3a6881d50450aa00f0d815bf4cab798d3e06189a0be23375af68ee`.

| Artifact | SHA-256 | Function or source ranges |
| --- | --- | --- |
| Current `ui-main.js` | `7e94cf712f4e3c66183611147d940fb6d1e0d1718c7706323b9cbcd7f0fa99de` | `pp` microphone volume [5008552, 5009613], `Gp` sidetone [5010081, 5012346], `fp` current page [5012598, 5012820], volume reducer [4590646, 4591057], sidetone reducer [4663820, 4664237] |
| `main.1bf7db68054f1dd4ae67.js` | `26824c8177d97b256adad2b010a59c3fe3dcb8a1cedc37f6245f6985b44fae86` | Model feature registration [2448852, 2449666], `Mr` writer [1680068, 1682059], volume event call [1789820, 1789872], sidetone event call [1790478, 1790534], original exporter [1810457, 1811704] |

Razinux supports editing these saved unassigned microphone fields. The saved audio editor opens directly to the Microphone page when this is the only imported capability. The original profile's global firmware equaliser, lighting, power saving and device configuration remain separate implementation tasks. System volume integration, sidetone firmware application and physical device readback require independent Linux validation. The reference replay made zero physical USB operations.

| Evidence artifact | SHA-256 |
| --- | --- |
| `chroma-stock-audio-exports.json` | `73138637cb803a84a1695fc78cb04d60c7f2570f6336afbccf347b4907d5122a` |
| `chroma-microphone-renderer-runtime.json` | `0476c402621810fe49d8a90c189be9f23ee7f5fbd13dcbf761bf41cc35feb1b2` |
| `chroma-microphone-audio-exports.json` | `92f1b28f26625743fb02bb01418c7fa4cd8c450a549cbde9262b00e2343959f2` |
| `rea-chroma-microphone.json` | `47dc814324605521ec5f897c1b3c4da799eb2c55f7ed44e2d8a1079c90ad9384` |

Native desktop acceptance imported the stock profile, opened the Microphone page, exercised the mute gate, Discard, Save to profile and restart with devices disabled. The saved setting values matched the reference export. Receipt SHA-256 `e6230c61de962a1d76f984e0915e115de4d48d9e883d3a8446bdddecb35b0bcb`.
