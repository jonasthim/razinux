# HyperSpeed and Orochi receiver performance routes

REA 6.7.0 recorded the original startup feature registration, connection constructor, pairing predicates and active polling getter in `ev_a442bcda8ae9cd45dfdc3190d1741a205ecb14fe5b6228adf46a4e095836fabe`. The pinned middleware artifacts were acquired on 20 December 2026. Runtime replays executed the original extracted registration calls with the original feature injector, then the original connection and polling routines, HID constructors and frame encoders. The isolated Windows-Electron user-agent fixture supplied an inert Electron bridge, a single receiver, and interface 0. No hardware was connected or written. Linux descriptors, firmware acceptance and the installed Windows application's active transport still require physical measurement.

## Recovered distinctions

| Synapse product | Constructor selected by original runtime | Polling query · payload |
| --- | --- | --- |
| Naga V2 HyperSpeed (180) | `rzDevice25DualLinkMouse` | Class `00`, command `8e` · profile 1 and padding |
| Orochi V2 (148) | `rzDevice25DualLinkMouse` | Class `00`, command `85` · single-byte zero body |
| Orochi V2 (224) | `rzDevice25` | Class `00`, command `85` · single-byte zero body |

Product 180 registers dual-link transport and an onboard polling capability. Product 148 also registers dual-link transport, with its onboard polling capability declared false. Product 224 registers ordinary USB transport with 10/25/10 ms out, out-to-in and in timing parameters. Its startup registration contains a nested `obmSupportFeature.pollingRate=true` value. The active polling getter checks the top-level `isObm.yes.pollingRate` field. In the actual replay product 224 selected the global polling getter, even though its nested feature flag reads true. The two Orochi product IDs require separate routing declarations.

All three original routes issued the same 90-byte opening probe body, prefixed with report ID zero at the Electron open-device boundary, to the fixture's interface 0. All three used class `04` commands `85` and `86` with selector 1 for the active DPI and stage bank. The fixture returned a 500 Hz polling code, 1600 × 1600 current DPI and two synthetic stage rows. This establishes reference request encoding and reply-decoder behaviour in the isolated bridge. The supplied replies are synthetic and establish no physical firmware limits or actual device identity.

## Artifact and function provenance

Ranges are exclusive UTF-16 offsets. Main entries and Windows driver binding hashes are recorded in [the product reference](hyperspeed-mouse-configurations.md).

| Product · middleware build | Core chunk SHA-256 | Constructor registry | Connect | Active polling |
| --- | --- | --- | --- | --- |
| 180 · `1.0.0` / `2611161215` | `f5bc8de0a6366b1df048bcc5de1bed8958004724d9787e3eddb62edd95b5c254` | `[2340029,2342255)` | `[2343906,2347695)` | `[2362299,2362686)` |
| 148 · `1.0.0` / `2611250617` | `311ab8f453cfefe569615b579761dcf05b2b9833ab764ec681f1e52a7d3520df` | `[2302457,2304683)` | `[2306334,2310123)` | `[2324727,2325114)` |
| 224 · `1.0.0` / `2611250618` | `73b6fd1c61c07696207976fe5c623c78ac4cb93dbe97614fecd200381787ba3a` | `[2302461,2304687)` | `[2306338,2310127)` | `[2324731,2325118)` |

| Product | Startup registration ranges | Dual-link predicates | High-speed polling predicate |
| --- | --- | --- | --- |
| 180 | `[188452,188523)`, `[188524,188628)`, `[188682,188725)`, `[188775,188845)`, `[188846,188896)`, `[188897,189011)`, `[189012,189160)` | `[1236851,1237026)`, `[1237027,1237164)`, `[1260489,1260981)` | `[2308880,2309452)` |
| 148 | `[161649,161720)`, `[161721,161764)`, `[161765,161869)`, `[165858,165934)`, `[165935,165985)`, `[165986,166134)` | `[1210085,1210260)`, `[1210261,1210398)`, `[1233723,1234215)` | `[2272699,2273271)` |
| 224 | `[161216,161337)`, `[161338,161381)`, `[161382,161486)`, `[165475,165578)` | `[1210089,1210264)`, `[1210265,1210402)`, `[1233727,1234219)` | `[2272703,2273275)` |

The full repeated startup and receiver-route receipts have SHA-256 `d0f3ace5ae0a69961a35222d18216e7b1d0e5b8a43feccf007be6b3229689b8e` and `75b51d19a85fdccdd179368dc4ff16a371c99474cd513383e726c68d66c9a20d` respectively. The [compact synthetic frame fixture](../../crates/razinux-protocol/tests/fixtures/hyperspeed-receiver-wire.json) retains the exact requested report bytes and synthetic reply pairs. The Rust test checks the existing encoder, polling selectors, correlated replies and class-1 DPI decoder against each product independently. No live route is enabled from this replay.


## Receiver battery and power queries

REA evidence `ev_f2c2e7285efce49587f6aa72882f31668d11d6d82a27c8b6aae0580903c96fd9` records the battery and power getter module 55052 and report definitions in module 96578. The same isolated original receiver routes were replayed twice, with four additional getter calls. Product-specific startup configuration was unchanged. Each product generated the same additional requests below.

| Getter | Class / command | Body size and selector | Synthetic reply · reference-decoded result |
| --- | --- | --- | --- |
| Battery | `07 / 80` | 2 · battery 0 | `00 80` · 50% |
| Critical battery threshold | `07 / 81` | 1 · zero | `0d` · 5% |
| Idle timeout | `07 / 83` | 2 · zero | `01 2c` · 300 seconds |
| Low-power mode state | `07 / 95` | 1 · zero | `19` · raw byte 25 |

The original low-power getter returns its first data byte directly. The critical battery threshold instead converts its raw byte to a percentage. Razinux's new shared `power25` read codec preserves the raw low-power value and requires a successful response with exactly one byte. This is separate from the existing critical-threshold decoder. The Rust fixture now checks all seven correlated read exchanges with the existing battery and timeout codecs plus the new low-power getter. The receiver fixtures establish request encoding and synthetic response interpretation. Physical battery and low-power reads remain unverified for these three products.

| Product | Power implementation module range | Power report definition module range |
| --- | --- | --- |
| 180 | `[717361,726670)` | `[726677,730334)` |
| 148 | `[696282,705120)` | `[705127,707848)` |
| 224 | `[696286,705124)` | `[705131,707852)` |

Power replay SHA-256 `b5ecf9a6b4deeb9b02b51fdf739fc3fc4e5efc6e00fd9490a1689d3fe086bc6b`.
