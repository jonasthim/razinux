# Barracuda X Chroma sidetone transport

The product 1396 middleware (version 0.0.1, build 2609301624) resolves the AudioMabelT3CDongle implementation when the device product ID equals 1396 and AudioMabelT3C for the other branch. The current model references the direct PID 1395 and receiver PID 1396. Both inherit the BillieT2 64-byte HID message implementation. Their constructor values select route byte 0 for the direct branch and 128 for the receiver headset branch. Interface 3 is selected by the product configuration. Linux interface identity and routing still require physical validation.

The original Mxic protocol module sends command IDs `0x18`, `0x98`, `0x19` and `0x99` for sidetone get/set and volume get/set. Its setter scales user percentages to 0–15 firmware levels using floor(percent × 15 / 100). The getter scales firmware levels to percentages using ceil(raw × 100 / 15). The original command methods, route selector, encoder, HID bridge and response parser were executed twice with inert synthetic replies. Each route covered both Boolean states, every raw getter level and every setter percentage from 0 to 100. Busy replies reported retryable failure.

REA 6.7.0 recorded the original code projections in `ev_5aebed665074a6c8bb78fe1772ab61ac6104ad085d12de093d6d344ecb79e5c1`.

| Artifact | SHA-256 | Function or source ranges |
| --- | --- | --- |
| `main.1bf7db68054f1dd4ae67.js` | `26824c8177d97b256adad2b010a59c3fe3dcb8a1cedc37f6245f6985b44fae86` | Model route selector [2265788, 2266011] |
| `6555.0b0d1dd5b31f468eb12f.js` | `82873f22809671311696ff6611867811de253778daee89a9193e31401268014f` | Command constant module 56555 |
| `AudioMxicDevice.890e224dbb896c648c86.js` | `e781c071d5b8bfddffcc655ee51626181c10c483eb4b22cc0ea5a5fd0ca598fc` | Protocol module 35910, sidetone method bindings [7121, 7245] |
| `AudioBillieT2.5f410261bc260e9bcab6.js` | `8acbcb0904a60d85ad0e5b5772716088356a3c532b0435ac6327801d49eb3216` | Direct framing values [4648, 4732], checksum [5745, 5832], general framing [6357, 6800], send/response processing [6800, 9410] |
| `AudioMabelT3C.aac669b264380b7fc3ed.js` | `5979b6a1fda94b8345ef3148d3c1da9c6b210befd426a315efff9c9f53e79c8f` | Direct model subclass |
| `AudioMabelT3CDongle.693cf15111936eaff61a.js` | `5834fbbe9aee281da172501f3da922f272918622eaa42a29a9504b388aead602` | Receiver framing values [4004, 4088] |

Razinux implements the independently recovered wire codec and preserves the raw level beside the rounded percentage. A successful setter reply is an acknowledgement. Device-level readback, route admission and application remain pending. The 242 exact request cases plus two busy-response checks run against the Rust protocol crate without physical I/O. The same shared framing now serves the independently measured BlackShark Valkyrie codec, whose existing command tests also pass.

| Evidence artifact | SHA-256 |
| --- | --- |
| `chroma-sidetone-packet-runtime.json` | `b50dc1a158a33bb3b70c5a6ca356abab428c0bb892ca6cd4e5f36f9dc7a66cc8` |
| `rea-chroma-sidetone-transport.json` | `f8cf3a612d89ece05c6b48b4c80d2cec1997c9af2439d2262131275e2e295df8` |
