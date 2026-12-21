# Barracuda X Chroma battery transport

The product 1396 middleware (version 0.0.1, build 2609301624) inherits battery and charging status getters from AudioMxicDevice. The exact model route selector, original inherited getter methods, shared protocol functions, packet framing and response parser were exercised twice using inert HID bridge responses on both connection routes.

Battery status uses command `0x21` and returns the raw first data byte. Charging status uses command `0x2a` and returns the first data byte with enum labels for 0 (NotCharging), 1 (Charging) and 2 (ChargingFailed). Other byte values have no label in the original result. Rust preserves their raw values as unknown charging states. Battery level is retained as a raw byte pending hardware validation of its units and range.

All 1,024 cases (256 possible raw values per getter on each route) match the Rust codec, together with two busy-response cases. The synthetic runtime exercises the original code with no USB access. Linux endpoint routing, physical battery level and charging readback remain pending.

REA 6.7.0 recorded the original code projections in `ev_5bc5c080fd4ce428a7650652fcd144158281c376189b37ec792005c1a2ef9aaf`.

| Artifact | SHA-256 | Function or source range |
| --- | --- | --- |
| `main.1bf7db68054f1dd4ae67.js` | `26824c8177d97b256adad2b010a59c3fe3dcb8a1cedc37f6245f6985b44fae86` | Model route selector [2265788, 2266011], charging enumeration module 42271 [907890, 909643] |
| `AudioMxicDevice.890e224dbb896c648c86.js` | `e781c071d5b8bfddffcc655ee51626181c10c483eb4b22cc0ea5a5fd0ca598fc` | Getter assignments at 6829 and 6866, shared module 35910 [15666, 37168], functions `Q` and `H` |
| `AudioBillieT2.5f410261bc260e9bcab6.js` | `8acbcb0904a60d85ad0e5b5772716088356a3c532b0435ac6327801d49eb3216` | General framing [6357, 6800], response parser [7986, 9410] |
| `6555.0b0d1dd5b31f468eb12f.js` | `82873f22809671311696ff6611867811de253778daee89a9193e31401268014f` | Command constants module 56555 [557, 8436] |

| Evidence artifact | SHA-256 |
| --- | --- |
| `battery-status-packet-runtime.json` | `59f3cd86e037d882232092ef34c323bfb96a0ff1afda76d4f41184a3f23b5fc8` |
| `rea-battery-status-transport.json` | `948e41b3871138e46c34531134e716380d8e327fb55905bda1f843032ecf1154` |
