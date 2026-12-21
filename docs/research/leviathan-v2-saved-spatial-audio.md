# Leviathan V2 saved spatial audio

The same pinned renderer and middleware artifacts recorded in the [playback equaliser investigation](leviathan-v2-saved-playback-eq.md) expose the Stereo and THX Spatial Audio toggle on both Leviathan V2 products. The original page and toggle callback, action author, event reducer, equaliser lifecycle and the two legacy storage writers were exercised in isolated Chromium. Both products dispatch an EQ event when enabling spatial audio. The compact Standard equaliser reapplies the selected preset. The named preset restores its default curve; Custom preserves its existing curve. Turning spatial audio off preserves the stored equaliser.

REA evidence `ev_ad6604ba4741cf09b723fae0e06d08bcc257287812dbc672a099c659f1bd3e42` binds the spatial component and storage path. Evidence `ev_482359ad6cdf7955b0fea9f0d88ecc6d74e9cc1990dba0a2c0037ec5f6158151` binds the EQ lifecycle, callback and mode reducer. The playback investigation pins the original `Sr` EQ writer. The spatial writer `Ir` and original UI ranges are:

| Product | Spatial page / component / reducer | Spatial writer | EQ `componentDidUpdate` |
| --- | --- | --- | --- |
| 1330 | `[5568390, 5569207]` / `[5491953, 5493276]` / `[5162788, 5163307]` | `[1468351, 1470147]` | `[5634672, 5637577]` |
| 1443 | `[5748286, 5749103]` / `[5672016, 5673339]` / `[5342489, 5343008]` | `[1462336, 1464126]` | `[5814661, 5817566]` |

The coupled replay started with the original stock Default curve, the observed edited Custom curve and a separately seeded named Movie curve. Every case ran an enable, disable and re-enable sequence twice. Enabling emitted a spatial update followed by an EQ update. Disabling emitted the spatial update alone. The six cases each produced five storage updates. Original export fixtures retain the reference profile hashes and correspond to the observed before/after state.

| Receipt | SHA-256 |
| --- | --- |
| `leviathan-spatial-runtime.json` | `c854fe7f44f144e5f576fa7f4a5d0618ce254f34ba95bf83a8868b5de31f186f` |
| `leviathan-spatial-eq-stock-runtime.json` | `71f88731ef6d2de361de3e4d6c7350c442bbfe00ba2e36d6416302d74c9c278c` |
| `leviathan-spatial-eq-custom-runtime.json` | `cad361f3747486601ca3e7cf129d83fd11a00657aabe85b926a9a20b2a13bace` |
| `leviathan-spatial-eq-named-runtime.json` | `905d28889f6f5ec8ca78e806d5c2397b67655c5de39bcad6011061f494faf4fb` |
| `leviathan-coupled-spatial-runtime.json` | `bc6ffbad0381e882622daee359e3c1ef2f022938bb844f227d2fb0d2e1653006` |
| `coupled-stock-before-exports.json` | `f9a765c3e094d65f96c8548ae606730ea63b4ca8b18a2b622e5e59ecb0c7b00c` |
| `coupled-stock-after-exports.json` | `f09cdc3d628316e35ea6c39559ffcac1afa744c1c67720304d07a8fc3b88c2af` |
| `coupled-custom-before-exports.json` | `4399868c6680c5f5a4c12ed10bb07b552bfab82da15c10ef82a8e159a2bd9cc6` |
| `coupled-custom-after-exports.json` | `600ac9c0502a490d048b2613f24e494782d012873af067551749e86c81c12332` |
| `coupled-named-before-exports.json` | `ca33b43b4556f1e19d0ac0c8a6f20f60d201e45a74116b21ba4ad1a44369b73a` |
| `coupled-named-after-exports.json` | `0b76fddc13eec9478e9dfc335f74365e322f2c85024d18e3dc2a8b9fb5a01ce9` |

Razinux saves the coupled spatial and EQ update atomically in the existing speaker profile editor. Physical audio routing, rendering and signal-processing equivalence remain outside this acceptance.

Native desktop acceptance exercised a modified named preset on product 1330 and the observed Custom curve on product 1443. The operator path included opening the Spatial page, editing, discarding, reapplying, saving and restarting the isolated service. Both persisted the complete expected equaliser and spatial settings.

| Product | Native desktop acceptance SHA-256 |
| --- | --- |
| 1330 | `762783d9bdfb5cb3d8398af9f585ced199247729a7e69bc7f7c4cb6117a0cd98` |
| 1443 | `60e530e791dfbda6161f5a5f72dddee66b2faba17b10b7b564c1d89bf22512d5` |
