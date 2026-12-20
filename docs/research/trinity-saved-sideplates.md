# Naga Trinity saved sideplate assignments

## Pinned reference

Product 103 uses middleware build `2610140919`, with its manifest, main file and native driver pins documented in [Legacy and Pro mouse configurations](legacy-pro-mouse-configurations.md). REA 6.7.0 analysed the original renderer and middleware projections in evidence `ev_ad8c711cf0801f731d3a3515e035889bc9fa48b7da1c86636bc5b12e02d504d8`. The middleware assignment writer `Kt` is at `[1546502,1550833)` in SHA-256 `055a41847e8e47d68aed1f3e50bdd8d7258be8e5df8cf29e331c1689b90710bc`. The original renderer layout module 1368 at `[157614,172868)` has main SHA-256 `1a2d36152c06d1c65e1dab7680643249d89ca90bdab150747ab8c1a408e8c982`.

| Renderer module | Chunk SHA-256 | `saveMapping` range |
| --- | --- | --- |
| `MapMedia.924b9e5b.chunk.js` (7068) | `5f60a8f6bf435db97bbe4c38a5e033ee7d552d48f9e95b4c69f665a77824bdf4` | `[2107,2318)` |
| `MapHyper.8ff7b076.chunk.js` (4918) | `10feb029aea71e29085c145f01f1272467c7a1bc9fad8261cd98d666b913459f` | `[742,1006)` |
| `MapKeyboard.7625a35f.chunk.js` (6223) | `37b770401772b9fbd3017a3343487f65d63935e2cb7253f0e807b17c7693f2a2` | `[6315,7008)` |
| `MapSensitivity.f86776af.chunk.js` (6903) | `3f537726fae396df9ead8eeb21d8a46582ec01f2e3e3718bff4d1d8f31972351` | `[3937,4115)` |
| `MapDisable.aac2771a.chunk.js` (4383) | `a640fa8eb7c9aab22cb8c7a0785c37f82c52ae1655bc17c0d9b02c1335d4eaa3` | `[723,896)` |
| `MapMouse.027619ee.chunk.js` (9119) | `c60fa668a957af229c534d044fa8fd838dae6f3d67c5449299f35df2eed61b9e` | `[4950,5249)` |
| `MapMacro.c1340ea0.chunk.js` (2508) | `c03947af035d5f6b2c0f63b1e53cec3b00d0f11ab67ecbd0db0dc7001d2ae6b6` | `[4516,4722)` |
| `MapSwitchProfile.732fcef4.chunk.js` (8361) | `7c7b87089aa084b51f53d1364700a0eb3d0ef2bea30d57f9d3b9c167df09590e` | `[3805,3994)` |

## Measured behaviour

Two isolated Chromium executions yielded identical layouts, authored mappings, middleware side assignments and original export output. The renderer runtime SHA-256 was `828921af8faf0dc7e8ac35400c4b3ff5f9e518e6df53492b1c27446ed8592b7b`. The original renderer declares nine top inputs on both layers and three independent sideplate groups of two, seven and twelve inputs. The middleware `getButtonSideName` returned `2ButtonSide`, `7ButtonSide` and `12ButtonSide` for selectors 1, 2 and 3. The actual original writer saved the separately authored rows under these keys.

The seven and twelve-button groups both use `KEY_7`, for example, but the original writer preserved Key A on the seven-button group and Key B on the twelve-button group in a single exported profile. Both groups also retained separate macro links on Key 4. A paired hold on seven-button Key 6 preserved the twelve-button default Key 6. The top authored rows include mouse repeat, disabled, media, sensitivity cycle and a repeating macro. The two-button plate includes a paired hold, chord and relative profile navigation. The original renderer offered repeat for all inputs except scroll rotation, and the wheel rotation macro menu allowed once, repeat and queue. Other inputs offered the five ordinary playback modes.

The renderer declares repeat-up and repeat-down defaults for the left and right tilt inputs, and these are also present in the middleware Base defaults. The firmware-facing `BUTTON_LIST` has separate `ScrollLeft` and `ScrollRight` identifiers and different scroll directions. Razinux represents the measured saved renderer defaults; physical direction and the underside profile selector still require separate evidence. The underside input is absent from the measured renderer assignment layout.

The Rust importer, model-qualified workspace and Buttons editor retain both layers for all three saved sideplates. The shared diagram uses the handoff’s original mouse artwork with independent marker groups including the circular seven-button plate. The Linux tests read the original generated profile, preserve all sixty editable slots and restore the seven-button hold without modifying the twelve-button assignments. Profile operations remain unassigned to local hardware. The current connected Windows process has yet to confirm loading these exact assets. No physical commands were executed during these replay experiments.

## Retained receipts

- `mapping-factory-replay.json` · `062db0ca505f057dba09abfb77f5a2f1f5f45ae52226dfa3a30ec5911cec18fc`
- `button-layouts.json` · `4391f56d0b715b15207fcea864acaa1c717f2ea410e84f0879aa277eaf3b1860`
- `trinity-button-options.json` · `658f14b9dc684f9e50b31bbdf3ee7fa0d04dd6cf4df86d8905dfd0a9a366757f`
- `trinity-button-profile-exports.json` · `43693ffea5a7fae6923be5a35256f8553c7e53b39e351501734fbee24ab315c1`
- `lazy-button-acquisition.json` · `80234119ed12442afdeceffbd9719237092e0c4df9ab37b16b0bdc7303d0942e`
- `trinity-profile-switch-acquisition.json` · `97113563753ee780a5960cf182bd68b164bd8da5f3a349eb115900f539793021`
