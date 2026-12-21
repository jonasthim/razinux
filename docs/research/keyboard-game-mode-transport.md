# Current keyboard Game mode transport investigation

Product 741 declares protocol 2.5 with analogue support and claim interface 3 in its current Razer middleware. Its device loader resolves pinned chunks 3159, 3689 and 1694 to the retained command tables, base class and `rzDevice25` driver. The original methods and their packet encoder and response parser were executed twice with an inert transport adapter. No physical operations occurred.

REA 6.7.0 recorded the original method and constant projections in `ev_cd85b881c8944ce45712c424653d5cd622d88eba5254bd3cfffc69032b880d75`.

| Operation | Report header (size/class/command) | Measured payload fields |
| --- | --- | --- |
| Get Game mode selection | `03 00 DA` | Slot, zero padding |
| Set Game mode selection | `02 00 5A` or `03 00 5A` | Slot, selection byte, optional extension byte |
| Get custom combinations | `0A 00 DD` | Slot, zero padding |
| Set custom combinations | `0A 00 5D` | Slot followed by three triples (key count, key 1 identity, key 2 identity) |

The reference driver accepts key counts from 0 to 2 and byte-sized key identities. The earlier product-specific saved combination writer sets or clears bits 1–3 of the extension field, preserving the other bits. Exact original frames for each operation and the inert returned payloads are retained in the protocol fixture. The Rust encoder and decoder reuse the shared protocol 2.5 checksum and transaction correlation. The decoder additionally checks the requested command, payload, returned slot, payload length and key count. These checks are deliberate Rust validation policy.

| Artifact | SHA-256 | Function and source ranges |
| --- | --- | --- |
| `rzDevice25.e0783d6686d34c4573c6.js` | `d3b05e65154b8a372e759119105daff76246aff5ca543d3dbaee61822cd94805` | _calculateChecksum `[111719, 111788]`, _getTransactionId `[111788, 111884]`, _createDataSend `[111884, 112178]`, sendCommand `[116451, 120975]`, getDeviceGameModeSelection `[273522, 273615]`, setDeviceGameModeSelection `[273615, 273716]`, getGameModeCustomKeysSelection `[273716, 274090]`, setGameModeCustomKeysSelection `[274090, 274950]` |
| `3159.0c0936379207fc0c047d.js` | `be731e1be0b4e3bccbcfb3eb9c2acf48a193a9678a481ffd868ad00be0ca2f05` | rr `[8489, 8515]`, nr `[8519, 8544]`, ar `[8548, 8585]`, ir `[8589, 8626]` |
| `6737.1105185963d8a285d1eb.js` | `b36a482b3081027f5913bdf4e6929cb817cb5dcf3d70a4162df4619ba47805e2` | ze `[1863529, 1863554]`, We `[1863558, 1863582]`, $e `[1863586, 1863610]`, Je `[1863614, 1863646]`, qe `[1863650, 1863682]` |
| `3689.6ef35972da55d29211a9.js` | `6086dfe3c574232d49e35f8f048a4b48a62cb5066d1d132abde894e392733d93` | Base device class module 11520 |

No product 741 Linux HID interface was present for physical verification. The Rust protocol API is available for testing and later device integration; no Gear hardware controls were enabled by this change. Physical readback, live application, device-wide state and onboard slot validation remain pending.

| Evidence artifact | SHA-256 |
| --- | --- |
| `gaming-mode-packet-projections.json` | `d0f0981a3ffb1d94d6be8ea3ca75269cb0479b1d0a0f3a0a7e0f86e1451d8459` |
| `gaming-mode-packet-runtime.json` | `74c67d7bcfca9e3117717c0fe030326fb297b291307f58c6c6ce46eb2abd5faa` |
| `rea-gaming-mode-packets.json` | `d46951bf9ccbe8759f216aded7728f9941b17c55a3c0dc74197e296cff689659` |
