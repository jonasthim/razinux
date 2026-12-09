# Native software mouse-recorder observation

An owned Windows scratch window received 18 deliberately injected mouse events
on 2026-12-09 UTC. The Razer software recorder returned the same 18 event
descriptors in 16 callbacks. This is a recording observation for one pinned
build and injected source, not physical mouse support or successful playback.

## Artifact and recovered functions

Installed `mapping_engine.dll` version 1.3.17.2 matched SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`
before the run and in a separate post-run query. The SDK's `getVersion` returned
1.3.17.2. REA 6.7.0/Ghidra 12.1.4 supplied these static anchors:

| Function | Recovered fact | Canonical evidence |
| --- | --- | --- |
| Mouse hook RVA `0xda8c0` | Copies POINT x/y and the complete mouseData DWORD; labels ordinary buttons, movement and wheels, while X-button messages remain numeric. Does not read the injected flags field. | `ev_5ed6d46f5a4d0fb2442bfb713cec8e621a938ee7ec7e6c73d630dbf48d2a1bd9` |
| Buffer flush `0xdac40` and count helper `0x1b59c0` | Movement passes 1000 as an element-count threshold; other messages pass zero. The count helper uses a 40-byte element stride. This is not a millisecond delay. | `ev_2ebbff3897fd8e8d9d828df69a450c9bc536416ed814746d3e2de197539980c5`, `ev_46311ba3ba6a44801ee76590b182ed100682fb929d5666cf2ad535fa5053bbf0` |
| Integer-field helper `0x1b55f0` | Copies a 32-bit value into a tagged scalar carrier without wheel or motion conversion. | `ev_6b3fda4909263104770dcc3116ae5de258b4d54b1d4b75451d9598e081cb54f5` |

Root verification independently mapped the native body ranges from the original
PE sections and checked source/bundle hashes. Decompiled code and vendor
artifacts remain private. The separate compiled-output parser's 16-bit data
field is not equated with this recorder's full DWORD.

## Measured input and native payloads

The scratch process checked its PID/creation epoch, exact foreground HWND and
window under the cursor before each call. Windows SendInput supplied five
balanced button pairs, four wheel events, two relative motion requests and a
separately labelled balanced left-button pair to flush motion. All 18 requested
records were inserted in 12 calls. Independent low-level hook observations and
window messages were retained beside the raw native callback JSON and exact
decimal item ticks. No Razer USB/HID device was exposed in the guest.

| Input | Actual native descriptor |
| --- | --- |
| Left/right/middle button edges | `lbuttondown/up`, `rbuttondown/up`, `mbuttondown/up`; data 0 |
| X1 edges | Numeric actions 523/524; data 65536 |
| X2 edges | Numeric actions 523/524; data 131072 |
| Vertical +120 / -120 | `mousewheel`; data 7864320 / -7864320 |
| Horizontal +120 / -120 | `mousehwheel`; data 7864320 / -7864320 |
| Relative requests (7,-5), then (-7,5) | `mousemove`; absolute screen positions (983,503), then (977,508), data 0 |

The low-level observer independently saw the negative wheel DWORD as unsigned
4287102976; native JSON used -7864320. The window's signed high-word wheel values
were +120/-120. These observations establish this representation for these
events, not Linux wheel units or physical high-resolution scrolling.

Delivered motion was (5,-4), then (-6,5), rather than the requested movement.
Native screen coordinates matched the independent observer. Requested relative
values must not be substituted for measured Windows motion or Linux counts.

Fourteen callbacks contained one descriptor each. The next callback combined
both moves and the following left-button down; the last callback held its up.
Each item's relative `time` contributed to the elapsed sum. The combined
callback's raw item tick matched the last event in that group, not its first.
Summing payload times reproduced every callback tick boundary exactly. This
extends the earlier [keyboard clock observation](native-recorder-runtime.md);
it does not establish native playback precision or wall/monotonic clock identity.
Trailing unflushed movement on stop was deliberately not tested here.

## Attribution limitation and cleanup

All 18 independent low-level events carried injected flag 1. The requested
64-bit extra-info tag was `0x52415a4d7ba0c04e`; the observer saw only
`0x7ba0c04e`. Every raw `tagMatches` field is therefore **false**. The lower
32 bits, event order, button/wheel data, coordinates and call intervals match,
but the reason the upper bits disappeared remains unresolved. The observation
does not pass a full-width tag identity claim, and the original records are
preserved unchanged. Six inert negative controls reject altered data, missing
events/callbacks, a wrong marker, a suppressed tag mismatch and inconsistent ticks.

Native recorder activity was 0 before, 1 during and 0 after. Started/stopped
callbacks, unregister and shutdown completions arrived. The worker exited 0
within its supervisor deadline without forced termination. A separate query
confirmed both owned processes absent, the scratch window destroyed, all five
mouse buttons released, no exposed Razer USB/HID device and the pinned DLL hash.

The first launch was blocked by the default PowerShell script policy before
the supervisor or worker ran. Its failure was retained. A fresh attempt used
an explicitly scoped PowerShell invocation; no persistent policy changed.
Private evidence retains source hashes, both attempts, raw observations,
supervisor outcomes, the independent post-run query and verification checks.

Physical sources, other injected flags, high-resolution wheels, trailing motion,
mixed keyboard/mouse streams, frontend editing/compilation, native playback and
Linux translation still need independent validation. No Rust mouse/wheel behavior
was implemented from this observation. The probe made no explicit device-setting
or USB API call; SDK initialisation internals are not inferred from that API list.
