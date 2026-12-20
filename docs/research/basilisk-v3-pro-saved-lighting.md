# Basilisk V3 Pro saved lighting

The pinned standard Basilisk V3 Pro renderer (catalogue product 170) exposes Audio, Breathing, Fire, Reactive, Spectrum, Starlight, Static, Tidal and Wave. The original effect author, parameter callbacks and reducer were executed twice in isolated Chromium. Fire selected an empty settings object. Starlight emitted its two colours, random state and duration 1–3. Wave changed from its default 12 (anticlockwise) to 11 (clockwise) and back. The original profile storage writer persisted every measured selection and its exported checksums were verified. The brightness switch and slider were separately executed through the original storage writer, including the disabled 100% state.

REA 6.7.0 recorded the renderer, original selection reducer, control constructors, middleware effect writer and brightness writer as `ev_fb517895d1dc62797ccad67c29eb17ca288de98850e39658a4bd5a90fe84b64e`. The pinned artifact acquisition and original build are documented in the [legacy Pro mouse research](legacy-pro-mouse-configurations.md).

- Renderer SHA-256 `087cd268ec3ef6aa35b38ab140bea8767e5b46b752c5ca4d8d74bdb4e6383f57`, reducer range `[4583105,4584247)`
- Middleware SHA-256 `fc0ef85ef10309546cf455d8d12a9d8c66d312dec25289a4d21d85159e28bc8e`, effect writer `xt` at `[1551561,1555149)`, brightness writer `at` at `[1509694,1512494)`

| Runtime evidence | SHA-256 |
| --- | --- |
| `legacy-quick-effect-options-runtime.json` | `8e008979086556ccef107959f93caf96299bf2688162b08db41a19fb11376c13` |
| `legacy-quick-effect-controls-runtime.json` | `55bd943604306349e8449859b19958c0087226f052d6884e94b10a62b2aa922c` |
| `legacy-quick-effect-custom-exports.json` | `69e270926296cb13be257e9dbbac6a34745585bf1677044289e0634a81fba0ad` |
| `legacy-brightness-runtime.json` | `4a5bafbd345dc988c8fc506d38c20caad52fc2b76fdbc1abc444ba953a1f3af3` |
| `legacy-brightness-exports.json` | `4f29d47c064a0314fd2c38c2736a5f6a4177fe33d17a67b3facd42f34b4f1052` |

The saved profile editor adds the measured nine choices, the rotational Wave controls and Starlight settings. The workspace validates the effect kind and permitted Wave orientation and keeps the separate vertical Wave controls for Mamba Elite variants. The independent physical Chroma execution remains pending.

The isolated Linux desktop trial selected Fire, saved clockwise Wave, edited Starlight duration to Long and verified the complete saved workspace after restarting. Desktop acceptance receipt SHA-256 `98bc1b179309931c2628e61e44142bb43088ef2e87bf3860736a1c4de5227ad8`.
