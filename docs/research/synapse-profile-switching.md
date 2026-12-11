# Synapse foreground events and Naga Pro profiles

## Windows App Engine

App Engine 4.0.896 declares its foreground subscription in
`electron/modules/sysutil/win/index.js` in the pinned ASAR
`e7a524aca1771251ca4f851441a97cac1c33929891b291ed34deb7adfc1831ec`.
The extracted wrapper has SHA-256
`98b61bcf1329c41206d6140f3baf9e31b8d8b5c1bf9ed7a3485e8910978a69e1`.
REA 6.7.0 record
`ev_9f76c8048aa99e57adf5a5c188b313bec79449506e395b360ca8469729c00c7d`
covers that exact file in a one-file input directory.

An offline Node runner executed the pinned `FFISysUtils.callDLL` and
`handleFFIEvent` with synthetic renderer and native callbacks. Two renderers
sharing a subscribed URL both received the foreground event. A renderer with
another subscribed URL received it independently. The fixture at an
unsubscribed URL and the destroyed renderer received no event. Stopping the
shared URL stopped delivery to both of its renderers. Only the last URL
unsubscription reached the native stop stub. The wrapper forwarded each
start call to the native stub, including the duplicate URL. The trace
SHA-256 is `5bd04a21ff900bfa6a28a13e41f33ab48d05354bc6b73111f2627e099f65ec31`.

The same installer’s `SysUtilsNative.dll` has SHA-256
`bc0387a0913c882a9cd82aa1a8e147d6408fc7bb7f77519f4f8860f16c5b17c8`.
REA with Ghidra 12.1.4 recovered its start and stop exports at preferred
addresses `0x180071bb0` and `0x180071fe0`
(`ev_0c0775fa40319043d26189bae00067d14534c060fc2ee5b50c3eb24eaf97abb3`,
`ev_6d0b1986aab6a2d7e85810a98dfc8a2f5cbf8c28d4c72fd89e155d1b5637765a`).
The hook thread at `0x18003dcc0` installs `SetWinEventHook` with event range
3 through 23, pumps messages and unhooks when the loop exits
(`ev_16a86a46d84c98df9366a89de500cec9d354b5d652e8a4f43ee94f8e15934fa1`).
The callback at `0x18003e680` filters that range to events 3 and 9,
requires zero object and child identifiers, and compares the event window
with `GetForegroundWindow`
(`ev_f892c0c85171697422a12d80f8b9e2c000e4707d003f19003b810111219ccf27`).
The provider's import reference and the independently inspected call at
`0x18003df2f` agree on the hook registration. These are recovered code
paths. The test did not start a Windows process or observe a real event.

## Runtime selection in the Naga Pro middleware

A separate offline runner executed the focus and game-state handlers from
product 143 middleware build 2611161215. Chunk `7846.f61ac09d901526264e32.js`
has SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The selected functions cover UTF-16 ranges `[155224,160106)` and
`[162955,163603)`. REA record
`ev_dca1fbea9e9dc7ccda8b6226f2944e1fb7802b99991e6c736c2518453ebef9b3`
records the exact-body projection. The harness supplied a linked-game table, current
profile, running-game list and modeled event consumer. It observed
`ON_SWITCH_RUNTIME_PROFILE` before the device task handler.

| Input to the middleware | Profile switch requested |
| --- | --- |
| Focus the alternate executable of the first linked game | The first game’s profile |
| Focus the primary executable of the same game with that profile already active | None |
| Focus the second linked game while the first remains running | The second game’s profile |
| Focus an unlinked executable while both games remain running | The stored base profile |
| Return to the first game | The first game’s profile |
| Focus an unlinked executable with an empty running-game array | None in the foreground handler |
| Deliver a separate game-stopped event for the first game | The stored base profile |

The first game’s duplicate activation refreshed its entry timestamp without
adding a second entry. The observed selection depends on the game identifier
and the current device’s link. These results exercise the supplied
middleware handlers. The Windows notification producer, game discovery and
the real device’s response to a profile switch still need runtime checks.
Use the separate process-stopped event when validating the empty-list case
on Windows.

The private record `synapse-foreground-reference-current` holds the
source pins, input harnesses and observed events. The profile trace
SHA-256 is `e16d95257e4038b76dec73b35a074a698f8551fe68933204de44f8f77dc7b0c6`.
The Linux window classifier was measured separately. [KDE foreground
observations](linux-foreground.md)
