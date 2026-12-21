# Barracuda X Chroma brightness transport

The product 1396 middleware (version 0.0.1, build 2609301624) uses the current AudioMabelT3C model brightness override and inherited BillieT2 brightness getter. The receiver branch uses the duplicate model implementation in its current lazy chunk. Both route through the independently recovered [Mabel audio report framing](barracuda-x-chroma-sidetone-transport.md).

The original getter sends command `0x41` and interprets the returned raw byte as `round(100 × raw / 255)`. The model-specific setter sends `0xc1`, rounds `percent × 255 / 100` and caps values at 100. The original methods were executed twice with inert synthetic responses on both connection routes. Every raw getter value 0–255 and every setter percentage 0–100 matched the Rust codec, including the endpoints. Busy responses retained the original retry classification. Razinux rejects setter values outside the supported percentage range and preserves raw getter values alongside their rounded presentation. A setter acknowledgement does not establish hardware readback.

REA 6.7.0 recorded the original code projections in `ev_595d184bc4166455e19fbcc17ede7ec2923ad90356308f35ef3cc2894b3e5210`.

| Artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| `AudioMabelT3C.aac669b264380b7fc3ed.js` | `5979b6a1fda94b8345ef3148d3c1da9c6b210befd426a315efff9c9f53e79c8f` | Direct `setChromaBrightness` [2486, 2573] |
| `AudioMabelT3CDongle.693cf15111936eaff61a.js` | `5834fbbe9aee281da172501f3da922f272918622eaa42a29a9504b388aead602` | Receiver `setChromaBrightness` [2491, 2578] |
| `AudioBillieT2.5f410261bc260e9bcab6.js` | `8acbcb0904a60d85ad0e5b5772716088356a3c532b0435ac6327801d49eb3216` | Inherited `getChromaBrightness` [9497, 9581], general framing [6357, 6800], response parser [7986, 9410] |
| `AudioMxicDevice.890e224dbb896c648c86.js` | `e781c071d5b8bfddffcc655ee51626181c10c483eb4b22cc0ea5a5fd0ca598fc` | Protocol module 35910, model brightness implementation `xx` and getter `mR` |

The Rust protocol crate replays all 714 exact request/response cases and two busy-response cases without hardware access. Physical Linux routing, brightness readback and optical validation remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `chroma-brightness-packet-runtime.json` | `f07f74589ad68366768fc6e8ea49693aa3a5fc55fa600bb4ab0f1604657102fe` |
| `rea-chroma-brightness-transport.json` | `ea79b5fc2febd8d6267cd8b91b6388e931a8c795c9bbce601776656f82ae0b60` |
