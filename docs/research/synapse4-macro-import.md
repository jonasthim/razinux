# Import standard keyboard macros from Synapse 4

Run `razinux inspect-synapse4 PATH` to see the macro records in a profile
export. With the Razinux resident running, save a selected record using its
one-based position.

```sh
razinux import-synapse4-macro PATH MACRO_NUMBER
```

Open or reopen Razinux and go to **Macros**. The import uses the record's display
name and assigns a new Razinux ID. An existing name causes the workspace
transaction to fail. The command saves an unassigned macro with **Once**,
100% speed and delays enabled. Playback requires a separate action.

The current path covers fixed delays, letter and number keys, F1–F12,
navigation, Enter and keypad Enter, and the measured left and right
modifiers. Macros containing unsupported keys, mouse actions, random delays,
loops, nested macros, launch actions or other unsupported editor rows fail
as a whole. Global Shortcuts and button assignments stay outside this path.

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
loaded Macro frontend, importing from the desktop, comparing delivered
playback and supporting the remaining editor actions are still open.
