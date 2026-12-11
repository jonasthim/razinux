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
getters described in the [readback evidence](naga-power.md). Physical
timeout and threshold writes require validating the selected path and
firmware response through a bounded write, independent readback and restoration.

Offline output SHA-256
`794edac3836dc7d6fb3e031193b6c1049416a269367c17bcc3ea8729c778e223`.
Physical GET capture SHA-256
`fd627b5d991d4bdd19fa8a4f76304de6e752401326ef2ce37defbae69bc2591b`.

## Power page event routing

The earlier Windows reference capture showed the Naga Pro receiver's Power
page with a 1–15 minute idle control and a 5–100% low-battery threshold.
The pinned [Naga UI](naga-pro-reference.md#frontend-and-middleware-are-separate-artifacts)
build `2610141010` declares these bounds. Its retained
`main.060d6222.js` has SHA-256
`2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa`.
The Windows capture establishes the displayed controls. It did not capture
a setting change.

REA 6.7.0 traced the two action creators, reducer broadcasts and middleware
dispatch through the pinned UI and middleware. The analysis evidence is
`ev_f4504257a610414ca10dbc51a35c140fe34ad6c5235e0dd3498110f27624a47a`.
The ranges below are half-open UTF-16 offsets in the UI main file or middleware
chunk 7846 as indicated.

| UI action | UI creator and reducer | Middleware dispatch and task wrapper |
| --- | --- | --- |
| Idle timer | [5253610, 5253679) and [4649661, 4650429) emit `ON_SET_POWER_SAVING_VALUE`. | Module `87190` [1754353, 1754577) dispatches to module `30525` [643247, 644445), which enqueues the generic idle task. |
| Battery threshold | [5255211, 5255281) and [4648860, 4649570) emit `ON_SET_LOW_POWER_MODE`. | Module `87190` [1754577, 1754793) dispatches to module `30525` [646576, 647535), which enqueues the generic threshold task. |

An offline Chromium harness linked those original action creators, reducer
branches, middleware dispatch cases, task wrappers and device codec. It
supplied the middleware admission decisions, bypassed persisted state and
provided scripted HID replies. The idle action for 2 minutes emitted the
120-second wire value and a separate getter. The 10% action emitted raw 26
and a separate getter. Both tasks completed on matching replies and rejected
stale replies. With hardware task admission disabled the UI events reached
the middleware and sent zero reports.

This Power page emits the scalar idle event. The separate extended event
`ON_SET_POWER_SAVING` routes through another wrapper to the legacy path.
The earlier unsupported auto-sleep reply constrains that legacy path. The
wired and receiver firmware's acceptance of the scalar-setting requests
still needs direct measurement and independent restoration checks.

Offline event-to-packet output SHA-256
`3130bce9eade6e87449d8808c8469bcd60b1b54363fc99fd6786459e34e9730a`.

## Rust protocol experiment

The protocol crate's optional `naga-power-write-lab` feature implements
guarded idle-time and threshold candidate transactions over an injected
transport. It requires firmware 2.1, mode 0/0 and an exact fresh baseline,
checks mode again before sending one SET, then checks a fresh getter and the
final mode. Restoration is a second explicitly requested transaction. A
failed or ambiguous post-SET result requires a fresh observation before retry.
The lab compares threshold bytes exactly so the original byte can be restored.
The Synapse task compares the decoded percentage.

The test fixture uses the earlier physical getter frames and the offline
reference's matching SET requests. SET acknowledgements, setting changes,
restorations and negative replies are scripted. The Rust tests check whole
frames, no SET on a stale baseline, explicit restoration, rejection or lost
acknowledgement, stale readback and mode change. The Linux transport
experiment below exercises those requests. The standard desktop and CLI
still offer only power readback.

The setters have an isolated Linux transport binding. The standard desktop
and CLI still offer only power readback.
The physical getter source has SHA-256
`9de0a0d08e72ea1436e0dc90b68628c25c0b07bb5e63ad30f22835ae5e5940b2`.

## Linux HID experiment

The feature-gated Linux platform wrapper admits the wired product and an
unchanged kernel USB parent under `dummy_hcd.0`. It rechecks the HID
generation and parent on both sides of each transfer. Once an admitted edit
fails, the session rejects further queries.

A Linux guest ran the wrapper as UID 1000 against the measured report
descriptor and a raw-gadget replay. The successful idle and threshold cases
each verified an edit and a separate restoration over 14 exchanges, including
two setting requests. The stale baseline issued zero setting requests. A
synthetic stale readback and an unsupported acknowledgement each led to one
unconfirmed setting request and no retry. The receiver and a mismatched parent
were rejected before any application HID exchange. The test guest had no
physical USB passthrough. Receipt SHA-256
`56c96fbfc23be4cb4fa9bea4a49c3110d439a1ca9f33e9225e5fd8c28e8f370a`.

## Resident power experiment

The `naga-power-write-lab` resident accepts one idle-time or battery-threshold
draft over its Unix socket. It resolves the observed connection handle and
checks the wired product and dummy controller before launching an isolated
worker. The worker keeps the selected USB generation locked through the
existing firmware, mode, baseline and readback checks. After a successful
read or edit, the resident reaps the completed worker before returning the
result so an immediate follow-up can acquire the same generation. A timeout
or disconnect after dispatch retains the generation permit until the worker
exits.

Nine Linux USB guest cases exercised 118 request and reply pairs. The
sleep timer changed from 60 to 120 seconds and back. The battery threshold
changed from raw 13 to raw 26 and back. Fresh resident reads matched both
edits and both restorations. A stale baseline, an invalid draft and a
receiver target sent zero setting requests. An unsupported acknowledgement
and an unchanged readback produced an unconfirmed outcome after one SET.
With the SET acknowledgement held in the kernel, both a transport deadline
and a peer disconnect kept the lock and blocked another write. The next
fresh read confirmed the scripted value after the acknowledgement was released.

The edited and restored values were simulated. Enabling these controls on
the physical device requires a measured firmware edit and restoration.
The installed desktop continues to offer power readback.

The physical getter source retained in the replay is the capture above.
An independent run of the pinned Synapse Power event harness reproduced the
matching, stale and task-disabled cases. Its output SHA-256 is
`04038c77335ce962cbf6d914f0cec7f762840302aa437c529e7b638bf6ea0526`.
The resident replay receipt SHA-256 is
`d8bb5985b255facf1cd6b31598a904e5039321f95c479ad80a6e26bf2ac7f76b`.


## Desktop Apply experiment

A desktop built with `naga-power-write-lab` can edit Sleep after and
Low-battery warning for the simulated wired Naga Pro. The reported Apply
capability and a fresh power read are required. The draft stays local until
Apply to device. The client sends one setting per Apply and retains the
observed raw baseline. Exact readback updates the corresponding field.
An unconfirmed result or stale baseline clears the editor until the next
read. Leaving the page discards a draft and closes any active Apply peer.

A desktop regression uses the real resident socket and a software provider on
the observed dummy USB topology. It exercises accessible controls, Discard,
Apply, exact threshold readback and recovery from stale idle-time state. The
setting and both UI paths remain an isolated experiment. The installed
wireless Power page still presents the reported readback.
