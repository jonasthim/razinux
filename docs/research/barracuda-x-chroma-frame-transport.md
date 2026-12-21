# Barracuda X Chroma frame transport

The pinned product 1396 middleware (version 0.0.1, build 2609301624) selects the current Mabel device class according to the product ID. Both classes expose a six-pixel limit and inherit the BillieT2 custom frame transport. The original lighting engine handler, inherited frame setter, packet constructor and HID bridge writer were executed with inert bridge responses on both routes.

The 64-byte frame starts with report ID 2 and transaction ID 96. Byte 6 contains the RGB payload length plus six, bytes 7–8 contain 15 and 3, byte 9 selects the route, bytes 10–13 are zero for a single row, and byte 14 contains the pixel count minus one. RGB triplets start at byte 15. The remaining bytes are zero, including the general packet checksum position. The original bridge sends only a write for these frames.

All 22 single-row cases match the original execution, including pixel counts 1–6 and six-pixel solid colours. The original multi-row replay uses the same row header on each row. Razinux supports the single-row codec and leaves multi-row encoding and physical LED geometry unverified. Linux endpoint routing and optical validation remain pending.

REA 6.7.0 recorded the original code projections in `ev_46bec5ea2be8adda59355a42c355d434d2ef7e2fe1e8362c5a70263228880a34`.

| Artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| `main.1bf7db68054f1dd4ae67.js` | `26824c8177d97b256adad2b010a59c3fe3dcb8a1cedc37f6245f6985b44fae86` | Model route selector [2265788, 2266011] |
| `AudioMabelT3C.aac669b264380b7fc3ed.js` | `5979b6a1fda94b8345ef3148d3c1da9c6b210befd426a315efff9c9f53e79c8f` | `setChromaFrameLightingEngine` [1120, 1537], LED limit [2365, 2380] |
| `AudioMabelT3CDongle.693cf15111936eaff61a.js` | `5834fbbe9aee281da172501f3da922f272918622eaa42a29a9504b388aead602` | `setChromaFrameLightingEngine` [1125, 1542], LED limit [2370, 2385] |
| `AudioBillieT2.5f410261bc260e9bcab6.js` | `8acbcb0904a60d85ad0e5b5772716088356a3c532b0435ac6327801d49eb3216` | `setCustomFrame` [3097, 3295], `setChromaFrame` [3993, 4120], `_createDataSendCustomFrame` [5960, 6357], `_sendCommandOut` [7129, 7986] |

| Evidence artifact | SHA-256 |
| --- | --- |
| `chroma-frame-packet-runtime.json` | `d95f0673557fea5a67e82e2d50df4ec505b0804e4abb0d462232f93e760f536e` |
| `rea-chroma-frame-transport.json` | `71c53e66960c03b1c200264b110bada3b612cd68ed9cfc7d433ecc8c615b0407` |
