# BlackShark V3 microphone transport

The six measured current PC, Xbox and PlayStation V3 and V3 Pro product configurations select the AudioValkyrie middleware class for wired devices and AudioValkyrieDongle for receiver connections. The [saved microphone investigation](blackshark-v3-saved-microphone-enhancements.md) identifies global firmware routes for sidetone and EQ. Their shared classes implement 64-byte general HID messages, with report ID `02`, transaction value `60`, command header at byte 10, and XOR across bytes 0–61 at byte 62. The original constructor and encoder use byte 9 to distinguish the receiver's headset route (`80`) from direct routes (`00`). The physical connection sequence determines which route is appropriate; the original receiver class also begins with the direct-command flag enabled. No Linux receiver association is inferred from this encoding.

REA 6.7.0 recorded the original class and dependency source projections in `ev_085881b01cff036fd5800e3f4de6c48a32ef33ba08fa47c45bba92ed9650df6b`. Original selected methods, the inherited packet encoder, checksum, and response parser ran twice for each of the six product configurations. The exercise supplied synthetic responses with an inert HID read boundary. Both route markers produced the same command content for every product. The device status `02` indicates successful parsing, while statuses `01` and `03` trigger the reference resend flag. A setter acknowledgement does not establish that the firmware applied the setting. The Rust codec does not send any reports.

| Operation | Request header | Response header | Data |
| --- | --- | --- | --- |
| Sidetone read / write | `18 00 00` / `98 00 01` | `18 01 01` / `98 01 01` | One byte, `00` or `01` |
| Sidetone volume read / write | `19 00 00` / `99 00 01` | `19 01 01` / `99 01 01` | One raw level byte, no scaling in the Valkyrie override |
| Microphone preset read / write | `16 00 00` / `96 00 01` | `16 01 01` / `96 01 01` | One raw index byte |
| Microphone bands read / write | `17 00 00` / `97 00 0a` | `17 01 0a` / `97 01 01` | Ten signed-magnitude gains for the read or write, one-byte setter acknowledgement |

The Pro configuration maps indexes 32, 33, 34 and 35 to Default, Flat, Broadcast and Esports. The standard configuration uses Mic boost for index 33. These product-specific mappings differ from names returned by the shared packet helper. The Rust codec retains raw preset numbers and rejects unsupported setter indexes. Band bytes 129–255 represent −1 to −127; the reference replayer exercised signed gains of −12 through +12. The Rust decoder rejects `80`, which cannot be represented in the signed gain type. The original general response parser correlates report length, report ID, transaction ID and the two command header bytes. It does not check the incoming checksum. Physical firmware responses, Linux HID access, set/readback equivalence, actual EQ bounds and global state integration remain pending.

## Pinned packet sources

The separately pinned product builds are documented in the previous investigations. These are the SHA-256 values of the exact lazy chunks that supplied the packet constants, shared methods, inherited transport and both device classes. The packet replay records the original function ranges and JavaScript source pins per product.

| Product | Module | SHA-256 |
| --- | --- | --- |
| 1398 | `6555` | `e70ced24823edfdb2678d8f3a08fdbd375e84c710258c31acbfe4c210e563518` |
| 1398 | `AudioMxicDevice` | `fa3583bdcb70bda70816ee986683e2e637c71e913a03ca7c3a99b2091476f83c` |
| 1398 | `AudioBillieT1Wired` | `3c369f1b5ca717c9d5540429fed29919f3dc7861ed33d7836db2ab9b62bd022f` |
| 1398 | `AudioValkyrie` | `513efc0c411c16df3b42d90284433c17a188aa90fe4eae7a3bcfe34d8b5c2dfa` |
| 1398 | `AudioValkyrieDongle` | `da69fcfc3fa043c0175eeb1716f78194a9daf1b2f84105a12fb04cbb03525f18` |
| 1401 | `6555` | `f3d1199c582730d1ea9fd2fddc58ba9522256fd7d58537843cf657de4cb6f23d` |
| 1401 | `AudioMxicDevice` | `6475d395e8ea7185b291d19596d3183b2a18d10fe6e39f9131a8abc7ab3a83ea` |
| 1401 | `AudioBillieT1Wired` | `80c43c906302cb977c2c56a9dc8d9cedb9d8d8589ef07abe7c7ec514a062a62c` |
| 1401 | `AudioValkyrie` | `e0d3de42676a4e64de3b15ccd9e60bcdef5408fb0b27a1a3ead523a90c9270e0` |
| 1401 | `AudioValkyrieDongle` | `b63582e4f49992dbfef819b6977e6b1346de12cf92f4104123be44a103e7c1ea` |
| 2638 | `6555` | `5618d2fba2d032903e6fa7a5d7f1fff6241db6858b96a1338db336444383d83f` |
| 2638 | `AudioMxicDevice` | `3decd666e3aeb8c689d9dcbe1a03221fa00a50f1a7ba3ff2a20da3cfd0b5e680` |
| 2638 | `AudioBillieT1Wired` | `36e295e6959b4540708986a6a92b53f69ecb6d11d173f3c923f474da3e9bfc19` |
| 2638 | `AudioValkyrie` | `f37b7386fd72d016d4fc28c65cfc7cb5b817bb74b0b191649dcac2b68559a805` |
| 2638 | `AudioValkyrieDongle` | `c1dcfc97e7adb03ef1d2c63afdfd647bdd67121129d795036b6276307bba3616` |
| 2641 | `6555` | `16a9e1a2c4178e5a06a9102aabd8841b23ef7c1a3eb3f0848a4d031b2fcc38c2` |
| 2641 | `AudioMxicDevice` | `fb1b8950f35c853e6761897aeb7726c006eb53f511b5d4b4be69f43e8d8992f4` |
| 2641 | `AudioBillieT1Wired` | `d127b769f60c331b14c39c18913f20692863fb2f90fe37b16653c44c7344d17d` |
| 2641 | `AudioValkyrie` | `904355c68b85dcdc409f99ce080d38aae098425ae2002c6ee8b56753266a7232` |
| 2641 | `AudioValkyrieDongle` | `6f28f01c8d4abf99f58f6cb27468a04f16f098c6a38c1fef8e29825004e4b82e` |
| 4124 | `6555` | `24b8bcb7368a55aabcb2aefad7714df86084d6049d11b324d21f39feb7e55542` |
| 4124 | `AudioMxicDevice` | `bf4cd9b777811a3546cb145fc6f6eb5d5213cc697f461185b54f172e46795025` |
| 4124 | `AudioBillieT1Wired` | `0eb3748a6420cd569121f54f0a3aa68d14c22230a8f789b96f3cac069a6d983f` |
| 4124 | `AudioValkyrie` | `ce322bf01007e010cd4f44b4567eaeb20b3166b9392bfd1d1a5c93b18437a098` |
| 4124 | `AudioValkyrieDongle` | `2b20a9ab002a4e51e209ea8fbdd1a370460d96d4594c6349a9d6c333c3524797` |
| 4126 | `6555` | `c15db23131ccea3debe7086921c6154bc2d83caf49cf9bb5272879c4d5e39799` |
| 4126 | `AudioMxicDevice` | `881be5e61aecfc6fb96899453aba04f079dc1b10a4a54f0976751851ef0a206f` |
| 4126 | `AudioBillieT1Wired` | `18cd0312626d0a48298aa04ae0f5cec7856c1f0ce19579626cb2b4261608172f` |
| 4126 | `AudioValkyrie` | `02d8b4341e25f7e4737516f4163242579f93dd78b162152fbc51d9f50a3c8d4b` |
| 4126 | `AudioValkyrieDongle` | `ff75c8b838b853af7d91b6de88b13fe4922348fb749823837d6642438a537db9` |

| Product | General encoder, checksum and response parser ranges in inherited AudioBillieT1Wired |
| --- | --- |
| 1398 | `[15760,16236)`, `[30408,30495)`, `[20974,22418)` |
| 1401 | `[15760,16236)`, `[30408,30495)`, `[20974,22418)` |
| 2638 | `[15768,16244)`, `[30416,30503)`, `[20982,22426)` |
| 2641 | `[15768,16244)`, `[30416,30503)`, `[20982,22426)` |
| 4124 | `[15764,16240)`, `[30412,30499)`, `[20978,22422)` |
| 4126 | `[15764,16240)`, `[30412,30499)`, `[20978,22422)` |

| Evidence artifact | SHA-256 |
| --- | --- |
| `valkyrie-chunks.json` | `396bb77bc110a8d746b7bba6590952952db6bcb396c1a72342362cf4158b8530` |
| `valkyrie-packet-runtime.json` | `0ef3bbf291b745ab07d657a3937553d3116773c50af7f39fe688cb31c26e16f9` |
| `rea-valkyrie-packets.json` | `96371aa2c8a028818e1e44715f4f8b23ad0528378cc7ae1e0ccac9218db84c8f` |
