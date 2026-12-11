# Naga Pro power setting reference paths

## Pinned reference

The Razer Naga Pro product page manifest identifies middleware build
`2611161215` and version `1.0.0`. The two verified inputs are
`main.bee4eb8d6801f212d751.js` with SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b` and
`7846.f61ac09d901526264e32.js` with SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
REA 6.7.0 recorded the static result as
`ev_df273ab3354923b2e109fe9fc68d987385776f613663cccc6e9a5364b85e6f69`.
The UTF-16 ranges below are half-open offsets in chunk 7846.

| Recovered path | Chunk module and range | Recovered behaviour |
| --- | --- | --- |
| Idle timer SET and GET | `57413` [1015257, 1015674) and `57938` [1023720, 1023745) for the SET header | Class 7 command 3 encodes seconds as two bytes, most significant first. Command 131 reads the timer. |
| Threshold SET and GET | `57413` [1014208, 1014703) and `57938` [1023464, 1023489) for the SET header | Class 7 command 1 encodes the percentage as `ceil(percent / 100 × 255)` for the tested synthetic input. Command 129 decodes a byte as `floor(raw / 255 × 100)`. |
| Generic idle and threshold tasks | `85191` [1560670, 1561658) and [1564076, 1564998) | The tasks verify a separate getter before reporting completion. The idle task multiplies minutes by 60 unless the single-profile flag is true. |
| Extended and legacy idle tasks | `85191` [1562329, 1563420) and `87887` [1900106, 1900482) | The extended task consults a product override or the legacy path. The legacy path asks for auto-sleep mode before reaching either write. |

## Offline evidence and physical scope

An offline Chromium harness ran the pinned command builders, transport codec,
decoders and generic tasks with a scripted HID bridge. Requests were checked for
interface 0, report ID 0, class and opcode. Returning a matching GET completed
both tasks. Returning the previous timer or threshold after an accepted SET
produced a mismatch. The low threshold test wrote the encoded byte 18 for 7% and
rejected a stale getter byte of 13. A separate generic idle scenario confirmed
the single-profile conversion branch using an injected flag. These were synthetic
replies to projected functions and establish neither hardware application nor
which settings route the installed Synapse UI chooses for product 143.

In the legacy scenario, the GET auto-sleep mode reply was the unchanged measured
status-5 reply from the wired `008f` mouse running firmware 2.1. The original task
caught the unsupported-command error after just that getter, before sending SET
or GET timer. This is separate from the successful physical timer and threshold
getters described in the [readback evidence](naga-power.md). Timeout and threshold writes stay unimplemented
until an actual selected path and firmware response can be validated through
a bounded write, independent readback and restoration.

Offline output SHA-256
`794edac3836dc7d6fb3e031193b6c1049416a269367c17bcc3ea8729c778e223`.
Physical GET capture SHA-256
`fd627b5d991d4bdd19fa8a4f76304de6e752401326ef2ce37defbae69bc2591b`.
