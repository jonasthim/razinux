# BlackShark V3 Pro active noise cancellation transport

The current separately pinned product configurations for BlackShark V3 Pro PC (1398), Xbox (2638) and PlayStation (4124) declare the global `activeNoiseCancellation` feature, `initFromDevice` and `supportsANCLevel`. The current standard V3 counterparts (1401, 2641, 4126) omit this configuration. The [microphone transport investigation](blackshark-v3-microphone-transport.md) records the source chunks and the inherited 64-byte general HID message codec. The [saved playback investigation](blackshark-v3-saved-playback-enhancements.md) records product build pins.

REA 6.7.0 recorded the original packet methods, global feature, and renderer projections in `ev_3329eaee913b312b37209f546ad58967cec7176729004d607962a2e1a28f6952`. Original methods and encoder/parser ran twice per Pro product and for each of the direct, receiver headset and receiver direct command markers with synthetic responses. Original renderer callbacks and the middleware global feature also ran twice per Pro product, using inert device methods and the original storage writer.

| Operation | Request header | Response header | Data |
| --- | --- | --- | --- |
| Read ANC status and level | `12 00 00` | `12 01 02` | Status, level |
| Write ANC status and level | `92 00 02` | `92 01 02` | Status, level |

The Pro renderer selects ANC or Ambient, with four discrete level buttons from 1 to 4 for ANC and no level buttons for Ambient. The feature converts logical status 10 to firmware value 1 (ANC), 255 to 80 (Ambient), and a disabled switch to value 0. The original setter method returns the requested status when a successful response is parsed. The Rust codec retains both response data bytes as acknowledgement data, and its read response preserves the reported level byte. Its setter restricts levels to the measured Pro renderer values, and its typed status reflects the three configured firmware modes.

The replay starts with an inactive ANC device at level 1. Enabling ANC emits `[1,1]`, choosing level 4 emits `[1,4]`, switching to Ambient emits `[80,4]`, and disabling the feature emits `[0,4]`. The original event storage wrapper independently fills omitted levels with 1; therefore the global persisted level became 1 after the status-only Ambient action while the middleware runtime retained 4. The feature read operation projected inert `[80,3]` into enabled Ambient at level 3. This discrepancy matters for future state integration. The feature clears stale profile data during initialization and stores ANC globally.

No Rust device I/O is introduced here. The exact packet codec is tested with inert fixtures, while actual device routing, firmware responses, global configuration integration and acoustic performance remain pending.

## Evidence pins

The exact packet class and dependency hashes appear in the preceding microphone transport investigation. The following source ranges are from the pinned middleware main and renderer files.

| Product | Middleware main SHA-256 | Renderer main SHA-256 | Global feature configuration range | Renderer component range | Renderer caller range |
| --- | --- | --- | --- | --- | --- |
| 1398 | `2587ef17711b837c0a580206a823674146966dea53f1a2d56aa3abfa4cf8bcca` | `43de3b3f9b54c9426cb14c60d363f6101ce73821453fbaf2c17cef7f358cdaca` | `[2494654, 2494777]` | `[5521289, 5521802]` | `[5524655, 5524672]` |
| 2638 | `8a9a49d1e467ead54ae67bfd920d7090b768792a2ce946db223462ddfc2ee08a` | `5bfc2e96e8157c672c442f59cdbed4d11b6f90f78b7922f4859d4e63e052cd59` | `[2494771, 2494894]` | `[5508256, 5508769]` | `[5511622, 5511639]` |
| 4124 | `acaf630b3f7bace04bad59c47d2a13b86bc5bd2744133dea5eea01230f5b681f` | `73dac0c17cfdd4d24e3e469b022b6f33a8daa67144da971d4d6e0f3e7953d110` | `[2494443, 2494566]` | `[5506551, 5507064]` | `[5509917, 5509934]` |


The global feature module 6760 occupies source range `[1377617,1384903)` for all three builds. Its methods `getDeviceActiveNoiseCancellation`, `setActiveNoiseCancellation`, `getANCStorage`, `setANCStorage`, and the event storage wrapper supply the state mappings. The `AudioValkyrie` and `AudioValkyrieDongle` wrappers delegate to module 35910 exports `WF` and `a1`; packet constants are from module 56555.

| Evidence artifact | SHA-256 |
| --- | --- |
| `valkyrie-anc-packet-runtime.json` | `1f92468924f792ddd334c13be2aa37ed725fe88a839488cf7249b17b9af33135` |
| `valkyrie-anc-feature-runtime.json` | `3ad517870649fea5b205eccf76fc1126daa651dc024d9062dcae6f8f1b5bc336` |
| `rea-valkyrie-anc.json` | `b9a05c46392c0c5fd41a84eb88bed05ce3bbd38713a38bce4564cf59ee6f9450` |
