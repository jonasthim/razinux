# Wired Naga Pro extended firmware readout

The development command `razinux naga-firmware-status [--device PATH]` reads
the four firmware fields of one wired Naga Pro (`1532:008f`). It uses the
ordinary-user device worker and the existing per-device access lock. The
receiver and Viper Mini remain outside the scope of this getter.

## Recovered reference behaviour

The pinned Synapse 4 Naga Pro product 143 middleware build `2611161215`
contains the chunk `7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Module `14397` defines the `00:87` request with a four-byte length at
bytes `167862..167887`. Module `12844`, bytes `127891..128103`, maps
the successful reply to `major`, `minor`, `internal` and `reserved`.
REA 6.7.0 recorded the bounded projection as
`ev_c69697d95dbb23017fc132045108f8893e27dbdb50345eb2943c6056d001bcb1`.
Two offline replays with the measured bytes reproduced the four fields and
confirmed that a refused request has no decoded version. The replay receipt
SHA-256 is `bb47b7ef966adc9b6bda336bbb1ae3a85059dd5bdd29b48fe999b58b1ef23991`.

## Physical Linux observation

On the wired control interface 00, report descriptor SHA-256
`7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`,
the basic `00:81` query returned `02 01` and the mode `00:84` query
returned `00 00`. The correlated `00:87` success returned
`02 01 00 00`. Both closing reads matched their opening reads on the same
Linux device generation. All five commands were getters. The physical
receipt SHA-256 is `37b26af878a8d42f670f75264753eb75ffbe4afb88daf5f920bbc8bc741a995d`.

Razinux requires mode `0/0` for this diagnostic and prints the four
observed fields only after the closing mode and the basic version agree.
This is a validation policy for the measured path. The observation records
`2.1.0.0` for future comparison in the side-button trial. Layer separation,
assignment writes and emitted input each require their own physical evidence.
[Side-button input validation](naga-side-button-linux-input.md)

## Device page

On the measured wired Naga Pro, **Device → Read on-board slots** also
reads the four-part version for the existing **Firmware** row. The slot
result is verified before the version query runs. The CLI and device
worker share the same mode and version checks. If the extended query
cannot confirm the four fields, the page can still display the independently
verified slots and basic version. The receiver uses its existing basic
version observation.

A source-built 1280 × 800 X11 desktop and ordinary-user resident read
the connected wired Naga Pro on interface 00. The Firmware row showed
`2.1.0.0` alongside the active slot and the CLI reported the same four
values. The USB node generation and both on-board button banks matched
before and after the read. The separate comparison used the published
alpha.51 diagnostic. No physical input was captured or setting written.
Private receipt SHA-256
`54bfa5ad460e2390c873d1a0407a113ec840d0cb132ce496ef47aa40f5aef187`.

## Updater version boundary

The separately acquired official updater `v2.03.02_r1` has SHA-256
`6ce8d05cdfebe7eb203b548cb94b7c66be444097dae5cf8134c4624508863c23`.
Its resource metadata identifies separate wired and receiver images
labelled `2.03.02`. Both Intel HEX record sets passed record checksum
validation. The resource extraction was static and no updater ran. The
measured device version identifies the tested firmware for diagnostics.
Matching the running image bytes would require separate evidence.
[Razer Naga Pro firmware updater](https://mysupport.razer.com/app/pre_page_check/redirect/%2Fapp%2Fanswers%2Fdetail%2Fa_id%2F4549)
