# Naga Pro wired polling-rate selection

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
