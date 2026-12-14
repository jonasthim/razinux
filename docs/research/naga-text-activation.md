# Naga Pro side-button input and Text Function

The saved Text Function, its host mapping and its physical trigger have
separate evidence. This study covers the first Text Function assignment
tested on each sideplate in Synapse 4 and Linux interrupt capture on the
cabled Naga Pro.

## Recovered reference behavior

The pinned renderer is product 143, build 2610141010. The middleware build
is 2611161215. Ranges below are UTF-16 offsets in the original assets.

| Asset | Relevant range | SHA-256 |
| --- | --- | --- |
| Renderer `main.060d6222.js` | `[74274,75226)` two-button editor, `[4635984,4636387)` assignment commit | `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa` |
| Middleware `main.bee4eb8d6801f212d751.js` | `[15602,25435)` stock assignment tables | `e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b` |
| Middleware `7846.f61ac09d901526264e32.js` | `[593964,598385)` save task, `[582737,583285)` active plate filter, `[1029441,1029721)` two-button selectors, `[2252389,2256032)` onboard admission | `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1` |
| Engine `432.49ac3b674c20fff352d7.js` | `[80394,80583)` input lookup, `[82702,83585)` mouse input, `[83980,84541)` keyboard input, `[86819,87531)` mapping merge | `98f883ea364dd49b2156e3772cf1c5e88a17f4154429a04a89585ccc4d62ad64` |
| Mouse module `7303.b9fe8721ed124c18b7a1.js` | Product 143 converter called by the onboard task | `eb58dfa5b7c61795c18ba03b938a02c5b80e0e0ada399753d97c84faddcbabca` |

REA 6.7.0 recorded the renderer and middleware route as
`ev_4358f233da7ff37d579912526ed5902bae767f26a57987821053ad87afa5bbd4`.
The pinned firmware admission table excludes `textBlockGroup`. Deliberately
calling the lower-level converter with a row excluded by this rule returned
function 0, size 0 and zero data for selectors 5, 80 and 64 in both banks.
That fallback supplies no firmware Text Function command.

The wired Windows input method at `0x1400037d0` in `RzDev_008f.sys`
1.0.0.71 compares current and previous lists for input reports 4 and 8.
Reports 5 and 9 pass through a different callback record. The driver
SHA-256 is `6c88125e071a2964680efc333ee6d239951bd9e3cb64123941d5af7fcefccaa3`.
The native REA run used Ghidra 12.1.4 and recorded
`ev_6a5ffefa48a3f9d60ed05a02afea11cdf24f347829d74f014b218fe9656ae920`.
[Driver, INF and interrupt completion evidence](native-driver-boundaries.md#usb-input-reports-and-remapping-capture)

## Measured Synapse replay

Two offline Chromium runs loaded the pinned assignment and middleware code.
The harness supplied profile storage, a device context and a task queue.
Each run replayed the same nine cases with Unicode and multiline saved
rows. The pinned profile and formatter accepted the two layers in these
configurations.

| Edited plate and stock input | Active plate | Saved rows | Host clipboard mappings |
| --- | --- | ---: | ---: |
| Two-button, `Button5` | Two-button (raw 1) | 2 | 2 |
| Two-button, `Button5` | Six-button (raw 4) | 2 | 0 |
| Six-button, `HPAD_NUM_1` | Six-button (raw 4) | 2 | 0 |
| Twelve-button, `SPAD_NUM_1` | Twelve-button (raw 3) | 2 | 0 |

On the active two-button plate, the host rows used mouse input 256 for
clipboard and 512 for the paired disabled release. The two rows kept their
individual Hypershift flags. The option to queue an onboard task did not
change the host output or admit a Text Function firmware row. As a positive
control, supplying the synthetic keyboard alias `KEY_6` directly to the
engine formatter with the six- and twelve-button text emitted clipboard
rows for both layers. The stock side-button rows still produced the output
shown in the table through the complete replayed task.

The two runs produced identical replay JSON, SHA-256
`bc5f5ecaf1acd7cff085877c9b9c9b234151e0036e4ebb6c1cd3835386231e0d`.
These results describe the replayed path. Installed Windows behavior during
a physical tap, a shortcut delivered by other paths and wireless behavior
remain unverified. [Saved Text Function and clipboard evidence](naga-text-clipboard.md)

## Measured Linux input

The published alpha.51 read-only tool identified wired firmware
`2.1.0.0` with six-button plate status 4. The captured bank comparison
read 30 rows in each bank with zero differing assignments. The separate
receiver reported an inactive link. Linux exposed interface 01 on both
USB transports, with 120 payload bits for report IDs 1, 4 and 5 in
both captured descriptors. The wired interface 01 descriptor SHA-256 is
`1a8ded231a2df9765104bf1d0de3449f35676de229dab0300892fda05735c40a`.
No physical tap was recorded during these reads.

An isolated Linux 6.18.67 QEMU guest enumerated the measured wired HID
descriptors through `dummy_hcd.0` and `raw_gadget`. Two runs each sent
a synthetic pair of 16-byte reports for IDs 1, 4 and 5. The test read
hidraw and both evdev nodes that Linux created on interface 01.

| Injected report ID | hidraw frames | evdev key events |
| --- | ---: | --- |
| 1 | 2 | Top-row key 6 down and up |
| 4 | 2 | None |
| 5 | 2 | None |

The sample payload used identical byte positions in all three cases.
For IDs 4 and 5, those bytes are only synthetic markers. A physical side
button and its layer still need to be correlated with the actual report
sequence. [Linux input diagnostic](naga-side-button-linux-input.md#capture-numbered-interrupt-reports)

The private receipt covers both Chromium runs, six Linux routing runs and
seven Rust capture runs. It records the measured descriptor, read-only
device observations, REA results and per-run hashes. Receipt SHA-256
`e4366822c1950467cbed9b28ef5811dece88b48cbfa9eade8489b1f89dc93531`.
