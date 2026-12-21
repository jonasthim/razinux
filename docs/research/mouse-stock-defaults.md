# Measured mouse stock defaults

The retained original stock exports cover 66 mouse catalogue products across
the [legacy Pro](legacy-pro-mouse-configurations.md),
[legacy wired](legacy-wired-mouse-performance.md),
[modern](modern-mouse-saved-performance.md),
[older wired](older-wired-mouse-performance.md),
[remaining modern](remaining-modern-mouse-performance.md),
[HyperSpeed and Orochi](hyperspeed-mouse-configurations.md), and
[Pro Click application profile](pro-click-v2-application-profiles.md)
investigations. The linked studies record the exact original middleware
and renderer artifact versions and hashes, REA evidence and isolated
runtime replay. The source files are stock exports, with no user
configuration.

On 21 December 2026 the verified 0.1.143 Rust CLI, SHA-256
`7e9a69df5df4ecf4d2778b770570f8e19259330b4b60de54a824c53a06387ebc`,
imported each retained stock file twice. Each invocation yielded identical
typed mouse settings and mapped assignment collections with fresh profile
and device IDs. The input fixture and per-product normalised projection
hashes are recorded in receipt SHA-256
`78f2ca5599171823d679b451a2864bdcec9f5d30a6b9ce96cbdcffe0c9816db0`.
The two stock Pro Click application exports are SHA-256
`7a3926bda95ecf97d671d7213722f26a6e2c169f0db7c6660c58b9478e274cdb`
(product 199) and
`107dd4bb8f4ce5529465131d1a2bf3c8f897e7383044f6a77f5fcd2448234532`
(product 208). The typed data in `mouse_stock_profiles.json` has SHA-256
`586aee0d977400f00bf94527f21fcb347f76a1449ffc3fa725e38a7edc119a6a`.
The product 185 importer reported two skipped stock button assignments,
which remain outside the projected controls.

Profiles adds these 66 options to the six existing specialised stock mouse
presets. Products 70 and 108 share the name Mamba Elite, 110, 113 and 152
share DeathAdder Essential, and 148 and 224 share Orochi V2. Catalogue IDs
disambiguate those display labels. The resulting saved mouse profile
preserves the original typed settings and assignment collections and starts
with a fresh identity and no physical target or macro binding. The mapped
profile contents for Orochi V2 148 and 224 were byte-identical after
normalisation. Products 199 and 208 retain the imported application-profile
boundary and the existing model-specific shared device defaults.

The original-export regression compares every embedded preset to its
corresponding import. The desktop creation test covers all 66 options.
Device communication and additional unmapped assignments remain subject to
their independent model and transport validation.

## Gear profile selection

The [recovered USB identity classifier](device-catalog.md#recovered-usb-model-classification)
associates 98 distinct USB product IDs with the 66 measured stock profiles
above and the four existing Basilisk V3, Cobra Pro, DeathAdder V3 Pro and
DeathAdder V3 Pro HyperPolling presets. This joins the two existing data
sets; no new USB requests or inferred protocol behaviour are introduced.
The classifier's version, artifact hash, REA function evidence and runtime
replay are retained in the linked study. Every raw USB ID is checked against
its original catalogue product ID and the stock preset's typed model.

Gear opens the matching active or unique editable saved profile. If no
matching profile exists, it opens the New profile dialog with the measured
preset selected. If multiple matches remain, Profiles allows the user to
choose. Variants with an explicit source product ID keep that exact identity,
including the two Mamba Elite products and the DeathAdder Essential variants.
The two Orochi V2 catalogue IDs share the previously measured identical
normalised profile and can use the same local saved settings. The connection
handle is checked again when the action is selected; the profile remains
unbound to hardware. Naga Pro and Viper Mini retain their native read paths.
