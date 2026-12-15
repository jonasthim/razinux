# Wired Naga Pro static preview in the USB lab

The lab can enter software lighting mode, send a static RGB frame and
independently check the original settings after restoring mode 0/0. Commit
`e34595c` adds this transaction to the pinned Linux device session under
the existing `naga-lighting-write-lab` feature. The platform admits it
only for the wired Naga identity under `dummy_hcd.0`.

## Reference and scope

The [Quick Effects trace](naga-quick-effects.md) pins Razer Lighting Engine
0.0.353, build 2610290805. Its JavaScript chunk has SHA-256
`e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522`
and REA evidence ID
`ev_16734fc6174372d9c2d3a8f667387ab2b083b82c940b4bb4e6b0ced5ebeef332`.
The pinned renderer replay executed the exact mode setter [1562519,1562950),
effect encoder [1086122,1086777), custom-frame wrapper [540236,540587),
frame payload builder [504545,504833) and frame encoder [508606,508900)
in Chromium 158.0.8127.107. These are UTF-16 offsets in that chunk.

The replay generated the mode 3/0 request, the custom-frame setup
for profile 0, region 0, effect 8, the static frame and the mode 0/0
request. The three aggregate pixels use the [wired render manifest](naga-lighting-frames.md).
The replay used an inert transport with fixture colour `#2468ac`.

## Razinux transaction

The session retains its advisory lock. It checks firmware 2.1, mode 0/0,
active slot 1 and sideplate status 4, then observes the whole brightness
bank and both effect selectors for each reported firmware region. It verifies
the operating context and region list across these reads.

The lab requests mode 3/0 and checks it through a fresh GET, arms custom
frames, checks software mode again, and sends one aggregate RGB report
without a feature-report readback. The session keeps ownership during the
requested hold interval. Its stream result describes mode and transport
observations. Physical light output remains a separate measurement.

After an attempted mode change the transaction asks to return to mode 0/0,
then compares fresh brightness and effect observations with the initial
values. Razinux leaves the stored effects untouched during cleanup.
The [reference teardown's Spectrum fallback](naga-quick-effects.md#offline-runtime-findings)
uses selector 1 and would be a separate setting write. A reset
acknowledgement and an independently matching restored observation are
reported separately. The platform rechecks the pinned device before every
operation and retires the session when the attempt or cleanup fails.

## Linux USB acceptance

Eleven disposable QEMU guests ran the source-built client as UID 1000
through Linux 6.18.67, hidapi, `usbhid`, `dummy_hcd` and USB Raw Gadget.
The gadget replayed the measured wired HID report descriptor and getter
replies. Changes made by the simulated firmware were scripted. It compared
each preview report byte for byte with the pinned renderer, aligning the
transaction counter. All guests reaped the gadget and removed its HID node.

| Guest case | Observed transaction |
| --- | --- |
| Static preview | Entered mode 3/0, armed the frame, sent it once and restored the original mode, brightness and effect observations. |
| Entry rejected or mode stayed at 0/0 | Sent the cleanup request. The original lighting reads matched. |
| Custom-frame setup rejected or mode changed after setup | Issued no frame. Restored and verified the original observations. |
| Reset acknowledgement rejected | The fresh read still confirmed mode 0/0 and the original lighting observations. The reset acknowledgement remained a failure. |
| Effect changed despite successful reset | Reported restoration unconfirmed after detecting the changed effect reply. |
| USB removed after receiving the frame | The retired connection received no cleanup write. Restoration remained unconfirmed. |
| Stale initial mode | Read the baseline mode and rejected the preview before any settings write. |
| Wrong device generation or receiver | Rejected before feature I/O. |

A separate Rust test covers a failed frame write with the connection still
available. It verifies that cleanup is attempted and the original settings
are confirmed. Native rendering, physical light output and device
restoration remain open. The preview has no normal desktop control.

Private evidence in `naga-wired-lighting-preview-current` includes the
renderer receipt, SHA-256 `ed3014bb428e37d31f9eb9877bf428abf0f47cab58708a93497ebbe4eea480ad`,
and the source-bound USB acceptance receipt, SHA-256
`bbe712de1e6a11ba0177d649f5540b9f5937e60fdcd335c8a7367009d49de0e3`.

## Resident and cleanup

Commit `4dd4c82` adds capability, start and poll requests over the normal
resident Unix socket under `naga-lighting-write-lab`. The resident checks the
current USB connection generation. An isolated worker shares the existing Naga
control slot and advisory HID lock with other device operations. Only the peer
that started the preview can poll its result. The request starts one static
frame with a 100 ms hold, a lab choice.

The result expires after 15 seconds. Once the operation has been dispatched,
the worker keeps its slot and lock through cleanup after expiry, peer disconnect
or a service shutdown request. The worker's separate 20-second budget bounds
that wait. The poll result distinguishes a failure before any write, a reported
attempt with separate stream, reset and restoration statuses, and an unconfirmed
attempt after a deadline, connection change or lost worker reply.

Seven disposable Linux USB guests exercised the source-built resident as an
ordinary user. The normal case rejected a poll from a second peer and completed
the preview and restoration for the starting peer. The disconnect and expiry
cases delayed a mode reply after the frame, rejected a competing preview while
cleanup was pending and read brightness again through the resident after the
worker exited. The expiry case used several individually bounded getter delays
to reach the result deadline. The shutdown case waited for reset and fresh
readback before exiting. Changed effect readback and unplugging after the frame
left restoration unconfirmed. The simulated receiver sent no feature reports.

The runner compared the four preview reports with the same renderer receipt,
verified response correlation and checked the mode, brightness and effect
readback in the USB trace. The private evidence receipt in
`naga-wired-lighting-resident-preview-current` binds the source, binaries,
fixture and all seven serial traces. Its SHA-256 is `154f6cc1d969688286cc0d9abde0a2f1eeb7293b7c15184b95cfd13f7df63fca`.
Physical light output and restoration remain open.

## Desktop preview

Commit `9ae3faf` connects the existing Lighting swatches and hex field to the
lab resident. **Read brightness** checks whether the resident offers the
preview for the selected connection. Each valid edit requests one temporary
static colour across all zones. The app keeps only the latest queued colour
while a preview is running. Leaving Lighting drops the queue. An unconfirmed
reset or restoration clears the observation and requires a fresh read before
the controls return. Colour selection leaves the workspace and profile intact.

A source-built desktop on private Xvfb exercised the real Unix socket with an
inert provider. It observed exact RGB values, coalescing during cleanup,
rejection of partial hex, retry after a refused request, and invalidation after
a mismatched effect result. The ordinary build and tests with a production
USB path or a resident without preview capability exposed brightness readback
without the colour controls. No test used physical mouse writes.

A separate QEMU guest ran the desktop and native resident as an ordinary user
against its simulated USB gadget, with no USB passthrough. Typing `2468AC`
recoloured the mouse drawing. The four host-to-device reports matched the
pinned renderer byte for byte after aligning transaction counters. The simulated
USB trace recorded one frame, return to mode 0/0 and fresh brightness and
effect replies matching the baseline. The resident and HID node were removed
on shutdown. The private desktop and guest receipt in
`naga-wired-lighting-desktop-preview-current` has SHA-256
`40414f09deb1e8102602553a2df29288812f887ed56ca154e39649394cde8d0d`.

The same preview transaction also supports an
[already-triggered Reactive pulse in the USB lab](naga-reactive-lighting.md).

## Animated effects through the resident

The simulated wired Naga Pro can now run one bounded cycle of Breathing,
Spectrum or Tidal through the same resident socket as Static. Clients
send a typed effect selection. The worker renders the rows, keeps its
device lock through restoration and exits before the resident confirms
the result. The request accepts fixed or random colours where the
verified renderer supports those modes.
[Breathing](naga-breathing-lighting.md) · [Spectrum](naga-spectrum-lighting.md) · [Tidal](naga-tidal-lighting.md)

The Spectrum cycle lasts 37,740 ms in the pinned Synapse reference. A
dedicated final worker exchange gives the longer previews time for the
full cycle and for setup and restoration reads. The ordinary worker
exchange limit remains 30 seconds. The resident retains the preview
result long enough to poll it and does not retry an uncertain write.

The original resident USB acceptance exercised these cases.

| Linux USB guest | Matching RGB reports | Result |
| --- | ---: | --- |
| Static | 1 | Original settings restored |
| Two-colour Breathing | 351 | Original settings restored |
| Spectrum | 944 | Original settings restored. The complete request took 45.7 seconds, including USB I/O and cleanup. |
| Random inward Tidal | 126 | Original settings restored |
| Tidal with the requesting peer closed | 126 | The resident rejected competing access while the worker restored the baseline. A fresh client read it back. |
| USB receiver | 0 | Preview refused before feature I/O |

The guests ran the normal resident and device worker as an ordinary
user against Linux USB Raw Gadget under `dummy_hcd`. The table compares
report bytes against the replayed Synapse rows. Physical light output
and timing still need separate acceptance. The private USB receipt has SHA-256
`70b8503a260064b1027700b6ece276b0bcae5a5a9072cf128c857078779de9bf`.

## Saved effect previews in Gear

Opening **Gear → Lighting → Edit saved settings** checks the readback and
preview capability of a simulated wired Naga Pro. Edits can then preview
Static, Breathing, Spectrum and Tidal using the saved effect parameters.
The saved brightness switch determines whether the editor queues a preview.
The brightness slider edits the profile's level. Reactive and Audio still
need an input source for live preview.

The editor keeps only the latest pending effect while a preview runs.
Discard and Save clear that queue and request a stop on the active preview.
The screen waits for the resident's cleanup result. Leaving the editor
clears the queue and signals a stop by closing the preview connection.

In the original fixture, the 1280 × 800 Gear UI and production resident ran
together on Linux USB Raw Gadget through the ordinary-user device worker. Selecting Spectrum
sent all 944 measured rows. A Breathing edit queued during Spectrum was
discarded without a second preview. The resident confirmed restoration
and successfully shut down, with the saved profile unchanged. The
desktop USB receipt has SHA-256
`71799a28acacba82e5aa4cac43d1163846e443eb0c00c6ebfde81baa0db5e6a8`.

The same desktop path later stopped a running Spectrum preview through
Discard. Its client kept the original job connection open until the worker
reset mode and read brightness and effects again. The USB trace matched 23
Spectrum frames before the reset. The queued Breathing effect sent no
frames, the saved profile stayed identical and Gear confirmed restoration in
1.34 seconds from Discard. The USB guest used the production resident and
worker with a simulated wired Naga Pro. Desktop receipt SHA-256
`9b61c3fdeadbed3f253a4c44de0aeb705472d56a60396bc83b5842a514e8f938`.

## Stopping an in-flight preview

When the requesting connection closes, the resident signals the worker to stop
after its current frame. The worker keeps the device lock while it leaves
software mode and reads the original brightness and effects again. The
resident keeps the worker slot until the terminal reply and exit are checked
under the original deadline. A stop detected before software mode starts
returns without sending a setting report.

The Linux USB guest closed the request during Spectrum after 20 frames. The
worker sent the matching 20-frame prefix, reset mode once and checked the full
baseline. A competing request was rejected while cleanup held the lock, and
a fresh client read the baseline in 1.72 seconds from disconnection. Completed
Static and Spectrum requests still matched all 1 and 944 reference frames,
respectively, in separate guest runs without host USB passthrough. The
private receipt SHA-256 is
`0a7e665e64c7c8e8381bad545217904f6c9fb40ba9409023a2ac044deb6a9255`.
