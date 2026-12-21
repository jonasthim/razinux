# Measured analogue keyboard stock defaults

The pinned original middleware configuration factories and profile exporters
used in [Huntsman V2 Analog](huntsman-v2-analog-saved-stages.md),
[Huntsman V3 Pro Tenkeyless](huntsman-v3-pro-tenkeyless-analogue.md),
[modern Huntsman](modern-huntsman-analogue.md),
[additional modern Huntsman](additional-modern-huntsman-analogue.md),
[Low-Profile Huntsman](huntsman-low-profile-analogue.md) and
[Reclusa Mini](reclusa-mini-analogue.md) were re-executed on 21 December 2026.
Those studies retain the REA 6.7.0 function evidence, current vendor manifests,
artifact versions and hashes. The stock run retains the original configured
DEFAULTPROFILE and calls the exact original profile export function, runner
and checksum implementation before any settings edits. Each export repeats
identically in isolated offline Chromium 159.0.8154.112. The replay verifies
all pinned source hashes and function slices and records zero hardware tasks,
zero configuration writes and zero external requests.

The verified Razinux 0.1.148 CLI (SHA-256
`e97420229960a9f17c705cf7fd8091ab6fcfc87fd7a591000aada7c489620f6d`) independently imported the eleven exports twice,
producing identical typed settings and fresh unbound identities. The exact
import receipt SHA-256 is `0f51e954f6d04dbc6bd25cc55c6fd9049c9afb005d446a5ec9050a130cc39761`.
The embedded `analogue_stock_profiles.json` SHA-256 is
`13883e77cc925177444041a0757f9a58ba2f08ae0f4b2a43cb7a82e6bb11a89d`.

| Catalogue product | Original stock export SHA-256 | Middleware entry SHA-256 |
| --- | --- | --- |
| 614 | `e2c5dc99af13cb189eea82378e32f1d83de656ef964c7ccf0c0acb913f4702bd` | `daf30396a45dfe4c2d73b62e9217852daa396d3e7655a3d782b25ee4208ce385` |
| 679 | `ea4b70b035e0c1faa0a287e6a4d23edec106f4eeea94f228533a1d650a7953d3` | `a289d5c20bc529ee478592da0bca8bbc73bf9ec48bc0422f611aff7f3cc03263` |
| 719 | `9bf5affa496579a9b7a1fce8bab2755efb5a125140509ae94a4c32fb9399c6cd` | `07c94479cea585e2bb2e4aaea51a3c757f208b45a87171db8996210217aaadb1` |
| 720 | `777aadc7b03685247fae9e6e30cedd6656987217642351391ff28ccc5721319b` | `a20bd5a40a8074d6ef034b5e56e371487b622a8685df3c3d9524d24e434a29be` |
| 721 | `bd0a490b2f8cb7e38452123abc9a4abc2322e0eb8742131ca3516b9c7586f3cb` | `94e3e76540be3ca3ed4f816454e2997c3a2ec10b2ecc4815bcffd0b6ae188326` |
| 728 | `8ca3ba83b2e85c5cb419c02659d4cbbf6126b47cc9081b6722521307c591e841` | `1daa63ba4aec0c02323fbb79789b43b92c275de7bfa607209c1588c094723be2` |
| 740 | `1d67980fa173099431bdfce60bb5070e88993769bff5c2bc9b47422293e31d67` | `1ed2a7734e4ccfc715700ec42d316de293028c1508c5a70027409667e85117be` |
| 741 | `f9fac729a1e9ad9cc37a6256a6f93cccac2d5cb494054d1960db141d35ef3298` | `c4faad49a9b57a3da48b22a9561744c3794587c7d8598d1154b552f2a39248b1` |
| 742 | `d1aa0ea9d20d7f5a91590958eec7585f5b1b2fe98020a6eb9ebf53d6cdcddcd4` | `cae0253c96d5291bfb80e05eadeb42d56c623c9fe09c2e49ca31cbe0cbc74dc5` |
| 746 | `80837388f11a40ecd1d37370bfbf003165e85525d3bcdf210f19b58ce306cc20` | `a72e7e0eac255b2cd48db80f506498c6d3822e6b38c189bd6cab6f31a0343a9f` |
| 756 | `e891749c6381f7ecfd9a05dfc7c6fa77815687135c8f99d2ab49799a42966cc3` | `ec69f8a0a76e899491f739b74d9d194a30f5299498c589dd689b81075823d51a` |

The profiles preserve each product's observed defaults, including the 105/105
raw global actuation pair on Huntsman V2 Analog, 1.2/1.2 on the modern models,
70% brightness on the Low-Profile Tenkeyless and 50% brightness with rightward
Wave on Reclusa Mini. The imported profile contents are the mapped settings
only. Device-level global Game mode, physical key calibration, additional
unmapped assignments and hardware application follow their separate evidence.
The Profiles creation flow uses the typed data with a fresh identity and
opens the existing saved Keys editor. All eleven original exports are retained
as regression fixtures.

## Gear profile selection

The [recovered USB identity classifier](device-catalog.md#recovered-usb-model-classification)
associates thirteen raw USB IDs with these eleven models and the existing
Huntsman V3 Pro preset. Reclusa Mini's observed USB and receiver identities
both select catalogue product 756. Gear loads a unique matching active or
saved profile, or opens New profile with the measured preset selected. If
multiple profiles match, the user chooses the saved entry in Profiles.
Analogue and digital model families remain distinct when matching saved
profiles. The runtime validates the current observed USB handle again when
opening the editor. The original catalogue association is a selection aid;
physical receiver-link identity and configuration remain subject to the
established model-specific validation. The combined measured keyboard routing
covers 67 models and 80 USB product IDs. All associations are checked against
the exact recovered classifier projection.
