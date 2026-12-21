# Measured digital keyboard stock defaults

The pinned, checksum-bearing `keyboard-family-stock-*.synapse4` exports
in the Rust fixture directory cover 55 distinct product IDs. The original
reference modules and exporters were isolated and executed as documented
in the [digital keyboard family](digital-keyboard-family.md),
[expanded family](expanded-digital-keyboard-family.md),
[legacy digital family](legacy-digital-keyboard-family.md),
[remaining family I](remaining-digital-keyboards-i.md),
[II](remaining-digital-keyboards-ii.md), [III](remaining-digital-keyboards-iii.md),
[IV](remaining-digital-keyboards-iv.md), [V](remaining-digital-keyboards-v.md),
and [VI](remaining-digital-keyboards-vi.md) investigations. Those reports
retain each source artifact SHA-256, REA evidence and runtime receipt.
The stock profile exports do not contain user configuration.

On 21 December 2026 the verified 0.1.143 Rust CLI, SHA-256
`7e9a69df5df4ecf4d2778b770570f8e19259330b4b60de54a824c53a06387ebc`,
imported each retained original stock file twice. Each invocation produced
a newly identified unbound profile, with identical typed keyboard settings
between the two runs and no imported macros. The evidence receipt SHA-256
`a828c71f8f79c452ed7d1ced6784fdcff3f8475ca6ceb44f07d4e986f12f14ab`
records each input fixture hash and normalised profile hash. The derived Rust
configuration data in `keyboard_stock_profiles.json` has SHA-256
`738dd140823870dfec93cde337bd5582a5991c624495e61f0d474f8f99b52f15`.

Profiles now creates a local keyboard profile from those typed values
without requiring a file import. The existing original-export regressions
compare every newly created keyboard with the exact original Rust import.
The desktop profile creation test traverses all 55 models. Model geometry,
assignments, lighting and Game mode availability continue to use the
existing measured family capabilities. No physical target is admitted by
this profile creation operation. Regional layouts, receiver-child identity
and physical HID application still require validation.

## Gear profile selection

The [recovered USB identity classifier](device-catalog.md#recovered-usb-model-classification)
projects 395 unique direct and dongle associations from the exact pinned
background-manager artifact and catalogue. Every one of the 55 measured
digital keyboard products has at least one such raw USB association,
including product 600 and its receiver 625. The Rust lookup joins only
explicitly classified Razer USB IDs to the corresponding stock settings.
The test checks every projected ID, rejects other vendors and ambiguous
shared receivers, and covers all 55 canonical keyboard products.

The desktop verifies the currently observed USB connection handle when the
user selects Edit saved settings. It prefers a unique matching active
profile entry, then a single matching entry across the workspace. It opens
the preselected stock profile dialog when no matching entry exists, or
the Profiles screen if several matches require a choice. The profile
remains unbound from physical USB. An observed keyboard receiver identifies
the reference model association, without proving a current linked child.
No keyboard was physically connected to the Linux host on this check;
the available Naga Pro identities were 1532:008f and 1532:0090.
