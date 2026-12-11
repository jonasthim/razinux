# Naga Pro polling-rate selection

On 10 December 2026, an offline renderer ran the product 143 Performance control and its reducer. With the wired rate set to 500 Hz, clicking 500 left the state untouched. Clicking 1000 selected that button and dispatched one `POLLING_RATE_SET_RESULT` action. The reducer emitted one `ON_POLLING_RATE` message carrying `{"pollingRate":1000}`.

The normal middleware runner received that emitted rate in a separate offline context. Its pinned startup configuration enabled onboard profile polling. With a wired device fixture and no HyperPolling or dual-link connection, the runner queried profile 1 before deciding whether to write.

| Starting GET | SET acknowledgement | Following GET | Observed runner result |
| --- | --- | --- | --- |
| 500 Hz | Success | 1000 Hz | Completed after GET, SET, GET |
| 500 Hz | Success | 500 Hz | Failed with `data not match` after GET, SET, GET |
| 1000 Hz | No SET issued | No second GET | Completed after the initial GET |

Every reply in this table was synthetic. The vendor code selected the commands, encoded the reports, decoded the replies and compared the rates. The GET used class/command `00:8e` with payload `01 00`. The SET used `00:0e` with payload `01 01` for profile 1 at 1000 Hz.

## Comparison with Linux

A separate ordinary-user capture recorded six read-only exchanges on the wired Naga Pro `1532:008f`. The HID endpoint observations matched before and after the batch. The device reported firmware 2.1, active profile 1 and mode/parameter `00 00` before and after. The global polling query returned period code 2. The profile 1 query returned payload `01 02`.

An independent offline check validated the report-ID prefix, lengths, status, transaction, class, command and checksums for all six replies. At transaction 6, the vendor runner's complete 90-byte profile GET matched the captured Linux request and the production Rust encoder byte for byte. The runner then received the unmodified physical reply after removal of its HID report-ID prefix. The pinned decoder returned `profileId: 1, pollingRate: 500`. With a 500 Hz target the runner completed after that single GET.

This establishes the profile 1 getter on the captured wired device and firmware. Applying 1000 Hz, measuring the resulting rate and restoring 500 Hz still require a physical edit and readback. [Wired diagnostic](naga-read-state.md) · [Protocol and polling selectors](protocol-25.md)

## Provenance and reproduction

Offsets below are UTF-16 code units with exclusive ends.

| Pinned product 143 artifact | Executed source |
| --- | --- |
| UI build 2610141010, main SHA-256 `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa` | `gO` button [5051408,5051874), `XO` control [5053624,5061812), wired action export [4558298,4558400), `GO` [5051364,5051407), reducer `mE` starting at 4618835 |
| Middleware build 2611161215, main SHA-256 `e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b` | Onboard feature configuration [261677,261806) |
| Same middleware, chunk 7846 SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1` | Runner `it` [1526090,1527245), routing helpers `be` [1913357,1913733) and `Ne` [1913735,1914000), profile query and setter in module 12844 [130076,130217) and [130218,130854), device methods in module 87969 [2005199,2005289) and [2005373,2005467) |

The UI and middleware pins correspond to REA records `ev_71f2df67a219ea2450f12f44b775d7279c6bb8f8a90d8423ccd9bd5beabfb14c` and `ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8`. [Reference acquisition](naga-pro-reference.md)

Private evidence under `naga-wired-008f-current/offline-polling` includes the renderer harnesses, captured calls, frames and Rust comparison. The UI trace SHA-256 is `a8d60d6d0f5d0d48cbaa57e99992ef4ce26cd99aa3a21e47e3f6ed0e83a76edf`. The middleware trace SHA-256 is `851fe561cd9f60b7edde3ee593fa96a4684dbc4edce8e1720fd45574d1c0cb44`. The separate raw Linux polling capture SHA-256 is `2934bb9b409a87f9ef5580d90c1361066f1ff993e3c2ced8322d688c6febe238`. The vendor replay of that capture has SHA-256 `88da3cf8cc18335ffe7c287798655a438756e8244a527c1d873dbecb06fa3a72`.

Sandboxed Chrome 158.0.8127.107 delivered the clicks. The harness supplied a presentation wrapper, captured the reducer's outgoing message, and passed its rate to the runner. The isolated bridge supplied synthetic replies for the edit cases and the recorded Linux reply for the separate getter replay. Installed Synapse loading, cross-process message delivery, wireless modes and physical setting changes were outside this experiment.

## Razinux Gear readout

In the development GUI, **Read performance** on the wired Naga Pro card
requests the stage bank and the stored rate for profile 1. The native worker
requires USB `1532:008f`, firmware 2.1, mode/parameter `00 00` and the
same connection generation. It checks active profile 1 before and after the
rate query. An unavailable rate leaves a valid DPI observation visible if the
connection and final mode still match. The receiver uses its own measured
scope described below.

On the connected wired mouse, the ordinary-user resident and source-built GUI
displayed **500 Hz · Profile 1** and all five DPI stages after the explicit
Gear action in a private X11 session. The polling row was absent before the
click. This is a stored profile value. Measuring report frequency and
changing and restoring the rate on hardware remain separate tests.

The private receipt `naga-wired-polling-gear/acceptance.json` has SHA-256
`3283ef8c10435cc074bacef2ddb5b0b18534bf9e065c67280830261e7b23cab8`.
It records both executable hashes and the before and after screenshots.

**Configure** opens the read-only Performance page for the selected Naga
connection. The 1280 × 800 source GUI displayed the five stages, highlighted
the reported active rank 3 and showed **500 Hz · Profile 1** after the
explicit read. **All gear** returned to the same observation. The runtime
receipt `naga-native-performance/runtime-receipt.json` has SHA-256
`6faae913dcc4367443c6cb42ab870620a61d5cf3052fdaf6b9eff4841faa260a`.
The software test also checks that the page clears its readouts when the
selected USB generation disappears.

## Active USB receiver readout

The ordinary-user Linux capture queried interface 0 on the active Naga Pro
USB receiver `1532:0090`. It observed firmware 2.1, mode/parameter
`00 00`, and active profile 1 before and after the stored rate query.
The getter `00:8e` with payload `01 00` returned `01 02`. The current
connection generation stayed the same. In a separate Performance capture
the link remained active before and after the bank and polling queries.

The pinned middleware chunk 7846 identified above also serves product 144.
The isolated runner exercised `be` and the profile getter with the receiver
product and no HyperPolling or dual-link connection. It received the
unchanged physical report body and decoded profile 1 at 500 Hz. The runner
completed with one getter for a matching target. This confirms the stored
rate for the measured context. The experiment did not measure report cadence.

The Razinux worker checks the receiver link before and after reading
Performance and verifies mode and connection generation. It requests the
stored rate only when profile 1 is active and checks that profile again
before returning it. Performance displays **500 Hz · Profile 1**
for the captured settings. A separate Linux desktop replay exercised the
native application and worker as UID 1000 against a dummy USB controller.
The nine request/reply pairs matched the physical Performance capture after
transaction-number normalisation. No settings reports were sent.

Private evidence in `naga-receiver-polling-reference-current` includes the
Linux polling capture SHA-256
`2d97cbf1b808ae0196a7a629b6ad86981bfe58ccb91d4e671abaa46f5303cc54`,
the pinned middleware replay
`1cd8c876652459f7685d5267060d0aa638e37a6dd5bfa5087447c6646e0cdf14`,
the physical Performance capture
`705147da5ce2172f305e6e63d2dbbe2ea0b0f7307064023411f70d471f2bfca4`,
and the desktop replay transcript
`78b28f8b9e744f512b2264254e88cf39d35f1186dad1f28ebcc8f1a59a1e841e`.

## Linux USB lab transaction

The feature-gated Rust polling transaction runs on the wired Naga Pro control
interface in the dummy USB lab. It uses the above measured GET and pinned
offline SET, with firmware 2.1, mode/parameter 0/0 and active profile 1. It
checks the mode and profile on both sides of each rate read. A changed
baseline refuses the draft before sending a setting command. The only SET
uses the captured slot selector, and completion requires a separately
correlated GET returning the requested rate.

An admitted failure retires the locked session. An error after attempting
SET leaves the rate unconfirmed. The transport polls a Busy acknowledgement
without resending SET. The same lock and USB parent generation hold across
the exchange. This admission and context policy is a Razinux guard informed
by Linux observations. The vendor runner evidence above establishes its
own rate comparison.

Five Rust tests replay captured firmware, mode, slot and 500 Hz replies
alongside synthetic responses. The complete GET and the 1000 Hz SET match
the measured Linux and pinned middleware requests after transaction-number
normalisation. Eight isolated Linux guests exercised the actual hidraw
transport as UID 1000. Their independent Raw Gadget transcripts reported:

| Case | Outcome |
| --- | --- |
| 500 → 1000 → 500 Hz | Two SET reports, a Busy poll without resend, separate readbacks and a fresh session reading 500 Hz |
| Stale baseline | Zero SET reports |
| Acknowledged SET and unchanged rate | Unconfirmed |
| Mode or active slot changes after SET | Unconfirmed in both cases |
| USB disconnect after SET | Unconfirmed and session retired |
| Wrong parent or receiver PID | Zero feature requests in both cases |

The guest used Linux 6.18.67-1-cachyos-lts and the retained wired HID report
descriptor. Private evidence in `naga-wired-polling-apply-lab-current` includes
the eight transcripts, request/response verifier, guest inputs and repository
source digests. The acceptance receipt SHA-256 is
`aefd31ae840f688cda1123b3653dcea20a96b327f42d2c715669f4511a2b5691`.
The guest has no physical USB passthrough. Packaged Performance still reads
the stored rate. A physical Synapse edit, observed report cadence and an
independently verified physical restore remain open.

## Resident and worker in the USB lab

The lab resident now accepts a staged polling-rate change over its ordinary
user-session socket. It advertises 125, 500 and 1000 Hz only for the simulated
wired Naga Pro. The request names an inventory connection and carries the old
and desired rates. The resident resolves the selected generation, assigns a
job to the requesting peer and sends the edit to an isolated device worker.
The worker holds the USB lock through readback. The resident and client check
that a verified outcome matches the requested rate.

Seven isolated Linux guests exercised the source-built resident, its device
worker and the captured HID descriptor. The normal case applied 1000 Hz
from 500 Hz and restored 500 Hz. Separate Performance reads after each
change returned the expected rates and the same sensitivity bank. The
receiver and stale-draft scenarios sent zero setting commands. Acknowledged
SET with an unchanged rate and a changed active slot both returned
unconfirmed.

Two additional transcripts held the USB acknowledgement until either the
worker deadline elapsed or the client disconnected. A second Apply was
refused before sending a setting report while the retiring worker retained
its reservation and device lock. After the delayed reply and worker exit,
a fresh Performance read observed the simulated changed rate. The initial
timeout fixture hit the kernel's own timeout first and also returned
unconfirmed. The revised fixture delayed the earlier firmware response to
exercise the worker deadline deliberately.

The private receipt in `naga-wired-polling-resident-current` has SHA-256
`e23d879d561628cbd39369c9a7e1a15186713fd0bcd58c857ff986eb65f778fd`.
It binds the seven guest traces, exact sources and binaries.

## Polling editor in the lab desktop

On the simulated wired Naga Pro, **Read performance** loads the stored rate
and the lab resident's available rates. Selecting a rate highlights the
draft and keeps the last device read visible below it. The dock applies or
discards one Performance edit at a time. Changing connections or leaving
Performance clears the polling draft. An unconfirmed write clears the
readout so the next edit requires a fresh read.

![Lab Performance page with a 1000 Hz draft and a stored 500 Hz readout](../images/development/wired-naga-polling-lab.png)

Three isolated 1280 × 800 X11 guests ran the actual desktop, resident and
device worker on a dummy USB controller. The first applied 1000 Hz and
restored 500 Hz through the dock, with matching readbacks. The second
received a successful SET acknowledgement with an unchanged rate. It
returned to the unread state and offered editing again after a fresh
read. Drafting and discarding produced zero setting reports. The third ran
the default desktop against the lab resident and issued only read requests.

The private receipt in `naga-wired-polling-desktop-current` has SHA-256
`a4b258747cacdeca7ba71f1d458afa2587de3721eacd753eb2ea42b5f3e50d64`.
It ties the X11 screenshots to the USB transcripts, source and binaries.
The packaged Performance page remains read-only. Physical polling-rate
changes, measured report cadence and physical restoration remain open.
