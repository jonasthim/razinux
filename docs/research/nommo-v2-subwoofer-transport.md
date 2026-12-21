# Nommo V2 subwoofer feature reports

The recovered current Synapse middleware routes the Nommo V2 Pro (1370) and Nommo V2 (1372) through `rzDevice25NommoV2Pro`. The [saved subwoofer investigation](nommo-v2-saved-subwoofer.md) records the current renderer, firmware gate and saved profile behavior. The application reads and writes profile ID 0. The setter validates integer levels from 1 to 7 before dispatch.

## Reference artifacts

Both products use middleware build 2611120909. The source chunks, their SHA-256 values and recovered functions are listed below.

| Product | Artifact | SHA-256 |
| --- | --- | --- |
| 1370 | `rzDevice25.f588cb1b8757002def69.js` | `41454db9ebee2a46f1c40d718e25e87a4e6509257e13511cfb70f024dcb29342` |
| 1370 | `rzDevice25NommoV2Pro.d2400fbe2420dac5f0c0.js` | `81a0224aae1cfa0aa53b095f78e3e1a1ee35cdfe5f04c64b5b5b56b9e6bcbeb7` |
| 1372 | `rzDevice25.b79e7185d1dba75d959b.js` | `e53ce42ad87846f99ac22d456f3854e0367ce5edf7cba617abc9700eadd59461` |
| 1372 | `rzDevice25NommoV2Pro.8052c5f8fafe64fbaa48.js` | `453d3d653540927153d5bae52ae9dd8b1f22dec7530bd92b1ce0d6ac377dc2e8` |

REA JavaScript application evidence `ev_3a741e26745fdaa0f38b837dc6dec6f2fbe560548194afca36caf3d5092a5073` binds the extracted original module factories and class methods for both products. `getBassLevel`, `setBassLevel`, module 37697 exports `OB` and `oi`, module 91422 constants `IL` and `on`, `_createDataSend`, `_getTransactionId`, `_calculateChecksum`, `sendCommand` and `_getUSBTransferInResult` establish the encoded fields and reply interpretation.

## Measured offline behavior

The original methods ran twice per product with an inert Electron bridge. Each run issued three complete 1–7 set/get cycles (42 requests), crossed transaction wrap from 30 to 0, rejected five invalid setter inputs before dispatch, recovered from a synthetic busy response and rejected a synthetic unsupported-command response. The two independent replay receipts are identical apart from product identity.

| Product | Replay receipt SHA-256 |
| --- | --- |
| 1370 | `0c509fd4ab470433cdd5b6f799286ac400ecb7ad19b4a26829b60ca409a5c561` |
| 1372 | `379a1ffaf32347878a54ce2882c899236c65df767da5d3ee53f6081d4aff3283` |

The bridge sends report ID 7 followed by a 90-byte protocol 2.5 body through `hid.sendFeatureReport`, using `hid.getFeatureReport` for readback. The reference reports length 91 and claims interface 0. The command header is `[2, 8, 0x87]` for get and `[2, 8, 7]` for set. The two payload bytes are profile ID 0 and the level (zero for a get request). The original bridge returns a 90-byte body and parses profile ID and raw level. Statuses 0, 1, 3 and 4 request retry, 2 succeeds and 5 or other values terminate.

## Rust validation and remaining scope

The independent `audio_nommo` codec reuses the established protocol 2.5 encoder and parser. It validates report ID, length, checksum, payload capacity, transaction correlation, profile identity and a minimum two-byte successful reply. The tests compare exact original request packets and both forms of the synthetic reply. Invalid values do not consume a transaction. The current model's getter returns a raw level.

The original replay supplied synthetic responses and a simulated USB endpoint. Physical Linux HID interface selection, feature report transport, firmware support, device readback and acoustic effect are unverified. A setter acknowledgement alone provides no proof of application. No resident hardware route or live UI capability is enabled by this codec.
