# Viper Mini DPI reference

The product-specific UI and middleware for USB `1532:008a` have been inspected
and exercised in an isolated renderer. Linux previously observed the Viper Mini
with three HID interfaces. Its firmware and physical sensitivity settings still
require measurement.

## Pinned reference assets

The official product 138 middleware manifest retrieved on 2026-12-10 is
byte-identical to the retained manifest: version 1.0.0, build 2610140919, commit
`72cbf870cd37f949d4b201b0c1356cdd00ad24c9`. Its SHA-256 is
`e78c6be5b7b0861b3f527eb474f8bad051041e0968c70ee07fce09be67af907f`.
The UI is separately version 1.0.1, build 2610141009, commit
`3893748c67ad54328192c8d5f4948601ca15e18a`.

| Actual downloaded artifact | SHA-256 |
| --- | --- |
| Middleware `main.55f51258861ac8e90982.js` | `d20f1a4c0afca24d155a5fa8d4a4c08b6cf59fd5dc3bb0cf38e42afaba732931` |
| Middleware `6120.86c7a03e55cb165f0b3e.js` | `ece242a1ecc05db1e7d12587f8ea44ecc053948df0f5274919dca2b8d4645758` |
| UI `main.b5ba5a24.js` | `74a895dc9932559259912bf1a3806bc1260f606cae35c6d03d1724ea9732b1a5` |

Locators came from the pinned AppEngine/background-manager loader, the actual
official HTML and the middleware startup chunk table. These are hashes of
downloaded bytes; filename hashes were not treated as SHA-256. Mutable public
routes were sufficient for acquisition. Cache preference means these downloads
do not establish what a running reference app loaded.

## Recovered normal stage path

REA 6.7.0 evidence
`ev_eaf0d88a0a1cf91c34205843a81635c17e877a28d6202fd738845e067542cef1`
analysed bounded exact-body source projections. Wrapper scaffolding is labelled;
parent hashes and UTF-16 ranges identify the vendor code.

UI `bE` at `[4566920,4568863)` emits `ON_STAGES_CHANGE`. Middleware `mt` at
`[1570613,1572522)` queues normal `dpiSetting` through runner `mJY`. Viper's
injector selects `setDpiStages`; middleware `et` at `[1770213,1771742)` sends
class 1 bank SET `04:06`, then GET `04:86` and compares returned rows with sent
IDs plus one. Converter `xe` at `[1758448,1758850)` packs visible zero-based rows,
X/Y and Z=0, with selected visible rank plus one. These ranges refer to the UI
file or middleware 6120 chunk above, respectively.

Middleware main module 93868 declares DPI 200–8500, step 100 and no independent
X/Y support. Those are reference declarations, not measured firmware limits or
authority to enable controls. No Naga observation is substituted for Viper.

## Offline edit through the Viper components

In Chromium 158, the pinned Viper UI's default profile supplied five coupled
rows with stage 3 at 1600 DPI. Entering 1700 in its numeric field and pressing
Enter emitted one complete bank callback, with that row at 1700 on both axes.
The Viper normal conversion and middleware runner then generated class 1 SET
`04:06` and GET `04:86` against a simulated device bridge. A synthetic reply
containing the original bank failed the runner's comparison. A second run with
the edited bank completed. Both runs used synthetic replies and sent zero USB
reports. These observations establish software behaviour for the pinned Viper
components only.

Actual loaded-module identity, initialisation/mode behaviour, UI selection versus
raw state, a paired reference edit/report/readback and independent Linux
validation remain required. Private acquisition receipts, source slices, loader
REA records and compressed source evidence are retained in
`viper-mini-dpi-reference-current`; vendor assets are excluded from releases.
