# Macro recording and execution boundaries

This 2026-12-09 REA inspection identifies producer-side contracts in the retained
Synapse 4.0.896 App Engine and Macro/Naga frontend snapshots. It does not establish
native scheduling, delivered input, stop preemption or release behavior. Vendor
bodies and assets remain outside public source and packages.

## Pinned sources and analysis coverage

| Subject | SHA-256 |
| --- | --- |
| Macro main.027c37dd.js | `83b888b88ebafaf1b557339083bf9ca30cdf58d7a57d96bf971fc7e8cfdc6d47` |
| Macro view-macro.8dd26c80.chunk.js | `5cd3f177d8a0681a0843df2e642b98f14e29c0daae8c066cd4272e021d45b2ae` |
| Macro view-keybinds.db067338.chunk.js | `b7c2734477d0cf7312cd857f67ee5115b34994a778c45415627ac712dc358464` |
| Naga MapMacro.5f8339f4.chunk.js | `8611acb0c396387d8182a3ce8069ce2b4a8560411c9f25ac22f3023f3facd99c` |
| Naga main.060d6222.js | `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa` |
| App Engine mapping wrapper | `32b0dab3a1a83a970b2501608d53c6544cab0c9a2b47054d7bd9a660fe4133c0` |

REA 6.7.0 local application analysis retained evidence
`ev_ea7e9c23f358d6f329e85ff9e4a37558c7b47fd52b9e20174656aa4f2cf1ce75`.
Its five selected subjects have partial semantic coverage. Optional Wakaru
readable recovery was unavailable; it was not installed. One supplemental Naga
main range is verified against the acquisition snapshot and outside that graph.
The wrapper bytes also match their retained original ASAR byte range. The known
ASAR integrity disagreement is not resolved by this extraction comparison.

All six subject hashes and 33 exact source ranges were independently rechecked.
The private index retains origins, ranges, hashes and corresponding REA nodes.

## Recovered static producer contracts

| Boundary | Recovered representation | Remaining measurement |
| --- | --- | --- |
| Keyboard identity | Recorder consumes `vkCode`, `scanCode`, `flags` and `time`; its callback also has a separate 64-bit `timeTick`. The key catalogue distinguishes virtual key, scan code, editor identity and HID usage. Main and keypad Enter share scan 0x1c. Recovered frontend conversion maps raw 0/128 versus 1/129 into editor/compiled-output flag pairs 0/1 versus 2/3. | A/main Enter/keypad Enter have a measured recorder trace. Other keys/layouts, simultaneous Enter pairing and actual playback/output need verification. |
| Mouse identity | Producer encodes button edges and separate vertical/horizontal wheel descriptors. Wheel payloads include raw 120/65416 values. Movement has a separate path. | Native wheel/movement units and actual OS-delivered events. These values are not Linux evdev codes. |
| Timing and save | Renderer treats per-event `time / 1e6` as seconds and compiles relative delay milliseconds. Native item ticks use elapsed-adjusted FILETIME microseconds; lifecycle ticks use a separate elapsed path. Hook relative subtraction is 32-bit. Compiler defaults include virtual cadence parameters `each: 5`, `delay: 3` ms and conditional `endDelay: 20` ms. Editor data and the native macro projection are distinct. | Six observed relative times match consecutive item-tick deltas. Selected counter backend, long-gap/wrapping behavior, virtual delays, scheduler jitter and cycle boundaries remain unresolved. |
| Trigger assignment | Once emits repeat 1; fixed repeat emits the configured count. Held emits a same-GUID stop descriptor on trigger-up. Toggle uses down flag 2 with up disabled. Sequence, Queue, Phased and the distinct PhasedMacro path have separate representations; editor loops are another representation. | Native admission, repeat/queue/interleaving, release ordering, second-trigger behavior and transitions. |
| Stop and query | Device-scoped stop requires a mapped device identity/GUID and returns an acknowledgement. Running/pressed query returns native counts; the Electron wrapper reduces these to a Boolean. | Stop preemption, raw count meaning, owned releases, overlap and zero post-stop events. A successful callback is not that evidence. |

The current Rust macro model stores [explicit key namespaces](macro-key-identity.md).
Its focused-window labels, absolute step times, speed and keep-delay options
remain project behavior. Their software tests do not establish these reference
contracts. Native capture/output integration still needs verified conversion;
translating vendor scan numbers directly to evdev
would merge distinct namespaces. The [isolated Linux kernel observation](linux-input-kernel.md)
measures only the separate OS output boundary.

## Runtime evidence still needed

Retained runtime evidence covers the empty Macro UI, loaded native module hashes,
isolated opaque storage callbacks and [native software-recorder observations](native-recorder-runtime.md).
The latter include lifecycle callbacks and six focus-checked ordinary/extended
keyboard edges. A later [saved-macro activation observation](native-macro-playback-runtime.md)
retains actual UI-generated macro/shortcut projections and an input-only negative
trace: the baseline A and shortcut edges arrived, but no macro A output was
observed in that no-Razer-USB/HID-device attempt. Successful native playback
remains unverified. Existing
native parser records identify keyboard/mouse fields:
`ev_3867dd49b08f76d02658a859f83c312b7cd00a32c9773a6a0902caf031c614e1`
and `ev_d5da4fe887080d56574b1512e29517233e79042b9d04334c31705797e136b0f6`.
They do not prove scheduler/output behavior.

In the isolated Windows reference session, observe one saved macro with ordinary
and extended keys, held inputs and distinct delays. Retain the exact deployed
macro/assignment projection, recorder callbacks and timestamped OS output. Compare
once/fixed repeat and interruption mid-delay by held release, a second toggle
press and explicit device stop, including raw counts and every subsequent edge.
Profile change, device removal, shutdown and overlap need separate observations.
Macro playback activation/scheduler/output entry points remain unresolved. No new
reference input was injected during this static inspection.
