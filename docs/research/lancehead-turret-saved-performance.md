# Saved Performance for Lancehead and Turret Mouse Xbox One Edition

Current official product 89 and 117 artifacts were reacquired on 20 December 2026 alongside the [fourteen older mouse products](older-mouse-performance-expansion.md). REA 6.7.0 configuration evidence `ev_954880dc9aea82ca008bb62756d8f97e0e63fd62825a88327bc31ab5812394b3`, original renderer controls `ev_7da73dc539d37ce9f0e88f3e6f3d0a966adba7e90b0e9d2871c25112b870558d`, profile writers `ev_ffc91e0ad11579bbab6b8fc2c5eb6965a0e3dd6c0f9dbb9b98817f06814e6b0e`, stage visibility `ev_7e97bb8006ed6ab39c74ba71b7f3e202bc3c41f521a5faf67a274e1a2a9e82c2`.

| Product | Middleware build | Manifest SHA-256 | Middleware main SHA-256 | Factory range |
| --- | --- | --- | --- | --- |
| 89 | 2611250617 | `16b09c8908dd35a6e379f3a7badfbeead72e8bbdc206209af088ff085a13fd1a` | `75727c5a8d2e8b4af5e5f33814c14aac374bdfd4f0a83c322ff26b1e8d9f1ae8` | 47277 · `[143493,152978)` |
| 117 | 2611250617 | `3cadf29848b17d38579ff46dcfb54bc40dc3e69e89554de5e2566b892819ec0a` | `335eca7b768c5cbae68b1098a3c71a4c3e68a6341792d958f9ea72cb1522f45f` | 9831 · `[143980,173735)` |

| Product | Original renderer SHA-256 | Polling constructor range | DPI constructor and render ranges |
| --- | --- | --- | --- |
| 89 | `89dfdca4ad8683a307e80c5ab5fb44b12ed97217f65a55201ec5665764ffb018` | `[4922750,4927862)` | `[4904516,4906880)`, `[4907153,4908376)` |
| 117 | `8013c8cd807577596b553bfe3d78f15a3b0fe3f0f38df53940e08790dc576eee` | `[4904713,4909825)` | `[4886468,4888832)`, `[4889105,4890328)` |

Two executions of the original pinned renderer constructors and callbacks exposed independent X and Y stages, a two-visible-stage minimum, and 125/500/1000 Hz choices for each connection mode on both models. Lancehead's original renderer uses a 100–16000 DPI range, 100-DPI slider increments and one-DPI numeric increments. Its numeric callback emitted 15949 DPI on X with 16000 DPI on Y and the original software profile writer saved those exact values with a verified per-profile checksum. Turret's original stock software record lacks the `pollingRateWireless` field. The receiver control presents three choices, and selecting 125 Hz adds that field independently of the wired selection. The original software writer produced separately measured stock, edited and stage-visibility exports for both products. These observations concern offline software profile editing. Device operation remains unverified.

Razinux derives the numeric and slider increments from the saved model capability limits and preserves numeric values between slider increments during idle frames. It displays the Turret receiver choices with no active rate until the user selects one. All edits use the existing saved-profile draft, commit and persistence paths. Physical application, receiver firmware modes, Buttons and Lighting remain pending for both products.

| Retained evidence | SHA-256 |
| --- | --- |
| `lancehead-number-runtime.json` | `c125be93878a1361da9dc10a773af8190d7407487c39feab969810348b4ab4a1` |
| `lancehead-number-exports.json` | `91af0e4379718bc988322076f8417f7aa5b76cdd909613f50ad3577652a51bec` |
| `older-mouse-performance-exports.json` | `f7fb31a657824a48e023ef74b9ac1071240b77ea91fcb9760bcf88be8f8ff563` |
| `stage-visibility-exports.json` | `2abfc959361797738085ec7c949204d83859d9bc4515d9e7b6f7d99df595f0db` |

Original checksum-bearing software profile exports are retained as Rust test fixtures.

## Linux desktop acceptance

Six isolated X11 desktop trials with physical devices disabled exercised the two models’ saved DPI stage and polling edits, stage visibility, and the special numeric DPI and initially missing receiver-rate cases. Opening Lancehead’s editor preserved the imported 15949 DPI value, the numeric field saved 15943 DPI, and subsequent slider movement saved a 100-DPI-grid value. Turret’s stock profile gained a saved 125 Hz receiver rate independently of the wired selection. Each trial verified draft isolation, persistence and resident restart. Resident SHA-256 `f16b84d610fb6bc46efc016d3928c069ed84cc4e7d247a677375b987e554cb00`, desktop SHA-256 `8342977a48ac6ba519c534768198737bf55acca459e76c5041a262d9d2575216`.

| Product | Performance receipt SHA-256 | Stage visibility receipt SHA-256 | Special control receipt SHA-256 |
| --- | --- | --- | --- |
| 89 | `6752114875261eb0a6d68ae631c7b5b69c95efa29e552b06b32b584bc080d02d` | `a8491a0e1ed5d065e8a45f7792265883aa7b6fba80d6ddb9bd390c9b09983d00` | `d00e7cc50db7636b52a3ce2cabf0cb3c58f9932cebf3f1276b5aae92eb272d14` |
| 117 | `32031557cc33a11b1dd5dce88a2774e235e61c5a54cd4da7fa21ccc364c5df44` | `81a257ae22f045792dc04589e91196164d9cda1e96f66da5386a936b0f5398f6` | `86468c24b30e2c795767a4edd3ac0138a52a64707bb64a8a9f009de5e2cdf066` |
