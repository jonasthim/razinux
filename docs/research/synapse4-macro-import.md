# Import standard input macros from Synapse 4

In **Profiles → Import**, choose a `.synapse4` file and select the macro to
preview. The dialog shows the macro name, step count and assignment state.
Press **Import** to save that macro to the workspace. A file containing only
macros works without an active profile. If the file contains both profiles
and macros, the selector labels the two kinds. A duplicate macro name makes
the confirmation unavailable.

Run `razinux inspect-synapse4 PATH` to see the macro records in a profile
export. With the Razinux resident running, the CLI can save a selected
record using its one-based position.

```sh
razinux import-synapse4-macro PATH MACRO_NUMBER
```

Go to **Macros** to view the saved steps. Reopen Razinux to see a macro
imported through the CLI while the desktop was open. Both paths use the
record's display name, assign a new Razinux ID and save the macro unassigned
with **Once**, 100% speed and delays enabled. Playback requires a separate
action.

The source-built desktop ran at 1280 × 800 under isolated X11 with the
resident's device access disabled. The workspace stayed at generation 1
with zero profiles and zero macros during preview. Confirming the import
saved "Recorded pointer" at generation 2 with 37 steps ending at 3112 ms
and no profiles. The private receipt in `desktop-macro-import.198FSM`
has SHA-256
`01aa63d4be8c0dec3feb2475d8c78e624379cd3e8ec1d2d1ba922a7e691de26d`.
The UI tests also exercise cancellation, duplicate names and switching
between a supported macro and a rejected record in a
[mixed export fixture](../../crates/razinux/tests/fixtures/naga-mixed-import.synapse4).

The current path covers fixed delays, letter and number keys, F1–F12,
navigation, Enter and keypad Enter, and the measured left and right
modifiers. It also covers left, right, middle, Back and Forward button
edges and the four ordinary scroll directions. Macros containing unsupported
keys, pointer coordinates, double-click rows, random delays, loops, nested
macros, launch actions or other unsupported editor rows fail as a whole.
Global Shortcuts and device button assignments stay outside this path.

## Recovered file and editor data

The pinned Naga firmware-independent middleware exporter (product 143,
build 2611161215) saves the macro GUID, editor events and macro playback
option in each attached macro payload. The display name sits in the
envelope. The file contains editor values rather than the stored
App Engine action projection. See the [profile file contract](synapse4-profile-files.md#recovered-file-contract).

REA 6.7.0 inspected the retained Macro frontend `main.027c37dd.js`,
SHA-256 `83b888b88ebafaf1b557339083bf9ca30cdf58d7a57d96bf971fc7e8cfdc6d47`.
Evidence `ev_70bc133e4d72580a87a134ee7bf014f4769f0bb313da6195e65f289bf3739533`
identifies that artifact. Module 629 supplies the key table. Module 4965
creates editor keyboard rows and compiles the emitted key and delay values.
The [earlier producer trace](macro-execution-boundaries.md#recovered-static-producer-contracts)
distinguishes editor makecode, Windows scancode and output state.

## Reference replay and Linux validation

Chromium 159.0.8154.58 ran the selected key catalogue, recorder and
compiler code from the retained frontend. The replay used six focus-checked
Windows recorder callbacks for A, main Enter and keypad Enter. For the other
keys, it passed authored raw down and up events through the same bounded
functions. The isolated renderer verified 70 scan-code and edge-state pairs, including
typed editor rows without an explicit scan code.
Main and keypad Enter compiled to the same scan code with distinct state
pairs, 0/1 and 2/3. The compiled fixed delays for the six recorded edges
were 0, 10, 938, 11, 955 and 21 ms. The replay then ran the pinned Naga
export task through a recording save-dialog boundary. The original Windows
key events come from the [native recorder observation](native-recorder-runtime.md#controlled-key-observation).

| Private evidence in `synapse-macro-import.UlIcIn` | SHA-256 |
| --- | --- |
| Browser replay receipt | `668e4cde5059b69579bd02fdc4efc72b5e06ebde26693a7091d34cebcd0332cb` |
| [Recorded-keys macro fixture](../../crates/razinux/tests/fixtures/recorded-keys.synapse4) | `61407fa493e32e101309388a381fbae42d1704f024f082ebad13df33b3852e9e` |
| [Keyboard matrix fixture](../../crates/razinux/tests/fixtures/keyboard-matrix.synapse4) | `b047636c3af5f05f4b021baab8db169622a3ebb4656e89b2770a4bfd9a245ec1` |
| Symbol-to-evdev comparison | `b0b2df3bb00f9f0385fd097fc38a4fd9d6bb0f4a879469987e515f82818f194c` |
| Isolated 1280 × 800 desktop receipt | `3a3d3c80ea60875a9d498af54067473c0fb4f72030af101c6ca00d937eedc550` |

The Rust projection resolves each supported vendor identity against the
corresponding Linux `KEY_*` symbol. The local kernel UAPI header
`/usr/include/linux/input-event-codes.h` has SHA-256
`ab968a3396f61fc674af9b796a212c98edf5331d0ef1c25734668491d090495a`.
Tests check the resulting workspaces through the ordinary local resident
with devices disabled. Applying the compiler's millisecond rounding to
editor delays preserves the replayed values in Razinux's microsecond
representation. Balanced key edges, supported event types and the existing
workspace duration limit are Razinux validation policy.

On the isolated X11 desktop, the source-built CLI saved the recorded-keys
fixture through a resident with device access disabled. The Macros page
showed eleven steps ending at 1935 ms, with separate Linux key codes 28 and
96 for main and keypad Enter.

The replay identifies the retained Macro frontend. The earlier probe
recorded the installed Windows native recorder independently. Matching the
loaded Macro frontend, comparing against successful Windows playback and
supporting the remaining editor actions are still open.

## Mouse buttons and wheels

The [Windows recorder trace](native-mouse-recorder.md#measured-input-and-native-payloads)
captured ordinary buttons, X1/X2 and both wheel axes from an owned scratch
window. The native DLL is version 1.3.17.2, SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
REA's native mouse hook evidence is
`ev_5ed6d46f5a4d0fb2442bfb713cec8e621a938ee7ec7e6c73d630dbf48d2a1bd9`.
In the pinned Macro frontend above, the motion-disabled recorder branch in
module 4965 at UTF-16 offsets [185778,188435) uses editor button IDs 0–4
and 6–9. The compiler branch at [176266,177351) turns them into held button
edges or a single signed 120-unit scroll on the selected axis. Those are
Windows descriptors.

The isolated Chromium replay passed the captured input callbacks through the
recorder and compiler branches, with pointer movement disabled. It observed
separate left, right, middle, X1 and X2 key edges. The wheel rows compiled to
vertical and horizontal descriptors in both directions. The pinned Naga
exporter wrote the resulting pointer rows and the six recorded keyboard rows
into one mixed fixture. This composition was authored for the Linux import
check. The Windows capture observed the mouse and keyboard separately.

| Private evidence in `synapse-mouse-import.H24XQe` | SHA-256 |
| --- | --- |
| Pointer and keyboard renderer receipt | `377bd3a920c88b8ce8249a9aee00d7dc2fa16020816adb0520d31aaab1161bbc` |
| [Mixed import fixture](../../crates/razinux/tests/fixtures/mixed-pointer.synapse4) | `89d298ecb1124f6a88524b919548864b6d676591bb5e116454a247cba0f38e8b` |
| Isolated Xorg delivery receipt | `b199a1d35bf0cc3c4ded35661606790e5183a6769bc30be51a3757d262bc0ab0` |

Razinux represents ordinary buttons as `BTN_LEFT` through `BTN_EXTRA`.
Each measured scroll action becomes one Linux input report with a signed
legacy detent and the corresponding signed 120-unit high-resolution
sample. The [Linux relative-motion observations](linux-relative-motion.md)
and [Xorg playback observations](linux-output-bounds.md#xorg-admission-and-application-observation)
record the Linux representations. The mixed import test verifies both
samples, exact deadlines, balanced input edges and admission to the
production playback plan.

The unmodified source-built CLI imported the 37-step fixture and played it
through the production resident in an isolated Linux 6.18.67 Xorg guest.
An independent XI2 window observer recorded all 26 expected events from the
Razinux virtual keyboard and pointer, including the two Enter identities
and all four scroll directions. Xorg preserved the event order within each
source. It delivered the final left-button release after the A press and
release, so this run establishes event delivery and leaves cross-source
timing and ordered delivery open. The resident and guest shut down normally.
