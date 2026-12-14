# Naga Pro text clipboard output

The [saved text assignment replay](synapse4-profile-files.md#saved-text-assignments)
produced a clipboard request on press and disabled output on release. The
experiments here isolate what happens after that request reaches the native
clipboard writer.

## Recovered native path

The subject is Synapse App Engine 4.0.896's `mapping_engine.dll` 1.3.17.2,
SHA-256 `c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
REA 6.7.0 used Ghidra 12.1.4 with its native decompiler. Addresses below
are relative to the DLL image base.

| Function | Recovered behaviour | REA evidence |
| --- | --- | --- |
| `0x22ef00` | Converts a counted UTF-8 string to UTF-16. The helper at `0x22ef7d` allocates space for a terminating zero. The format helper at `0x22c67a` supplies format 13, and `0x22f000` passes the allocation to `SetClipboardData`. | `ev_ca19b43bbed7d0439a62c87656b0e26f0d906c40af02edf1a630d00c730b04d2` |
| `0xb87b0` and `0xb94c0` | The paste endpoint samples modifier state and prepares separate key tasks. The callback constructs four task records in the order `0x10000001d`, `0x10000002f`, `0x2f`, `0x1d`. These contain the Control and V scan codes and separate edge flags. | `ev_731a3b289561990fabc4ed579df690f5f3f134160b34d15e9a2e76345801a73f`, `ev_8cddfae4b046ee741ab797c961add01181ad225cff90908328f00e5566c5251a` |
| `0xbbf70`, `0xbd490` and `0xbd0f0` | The clipboard service prepares sequenced tasks, including a callback submitted with the raw delay argument 500000. That callback decrements the pending count and takes format-dependent clipboard branches when the count reaches its closing path. | `ev_0bdae348536a3ccf3733ba82b595f9c51200d755689a764357bec1f2ba150757`, `ev_e6548e7c98ba6dae524e3a070b98eb9bd150eaa91479c45fd32b3be7e819e946`, `ev_c3527844dac4242beefee32b924bd6ea0f61a1ad385c3da6c4dcb54d77c8dd28` |

The call and import addresses were checked in the original PE. The task
records describe scheduled work. Actual delivered keys, delays, resulting
clipboard state and behaviour when another process changes the clipboard
require runtime observations of that path.

## Isolated writer observation

A scratch Win32 process in Wine 11.23 loaded the pinned DLL and checked the
entry bytes at `0x22ef00`. The harness opened and cleared the clipboard in
its own Xvfb display before giving the vendor writer a counted UTF-8 string.
A separate Win32 process read `CF_UNICODETEXT` while the writer was alive.
It checked the UTF-16 bytes and zero terminator, then reported the same
clipboard sequence as the writer.

In a second run, a separate Linux X11 client queried the owned selection
with `XConvertSelection(CLIPBOARD, UTF8_STRING)`. It compared the returned
bytes with the original input. The experiment ran without network access,
with a private Wine prefix and X server.

| Input | UTF-16 code units | Native X11 bytes |
| --- | ---: | ---: |
| ASCII with surrounding spaces | 11 | 11 |
| Mixed Unicode, combining mark and emoji | 11 | 21 |
| Line break and tab | 17 | 17 |
| 250-unit boundary including an emoji | 250 | 252 |
| Empty string at the writer boundary | 0 | 0 |

All five inputs matched exactly in both consumers. The saved assignment
editor requires text before saving. The empty input here exercises only the
lower-level writer. The runtime receipt SHA-256 is
`31b4b22d48ed2df36802f045112fbaa311e05f9dadf8d9a901084d594eba2685`.

## Isolated completion callback observation

REA identified the snapshot request at `0xbcc90` and the Unicode restoration
helper at `0x1dcf38` on the same pinned DLL. The snapshot request resets
the storage slot and supplies an asynchronous data callback. The Unicode
helper reads a counted UTF-16 string. Evidence
`ev_a41176cb8096b643c1e43774c97ceabae511c8d995fb75a64fb3b66efd615cac` and
`ev_0b611b738d8d07b620f506607f5dc5b2d55747a9ae0cce2b0c90eb39d2975489`.

Two private Wine runs directly called `0xbd0f0` with a reconstructed
pending count and a plain-text snapshot. With two operations pending, the first
completion left the temporary clipboard and its sequence unchanged. The final
completion restored the supplied Unicode text and changed the sequence. In a
separate case the harness verified that a second scratch window owned a newer
copy before invoking final completion. The callback then replaced that copy with
the supplied snapshot in both runs. These are observations of the callback
under the supplied state. The installed application's preceding tasks and
conditions for reaching final completion remain open.

## X11 restoration and newer copies

An isolated Xvfb experiment used separate X11 connections for the former
owner, temporary owner, competing owner and reader. It captured UTF-8 text,
HTML and an opaque 16-bit property before taking ownership. The original owner
released its data on ownership loss. The temporary owner restored the saved
bytes, target types and property formats from its own connection.
[X.Org selection conventions](https://xorg.freedesktop.org/releases/current/doc/xorg-docs/icccm/icccm.html)

Three runs reproduced these results:

| Scenario | Observation |
| --- | --- |
| Former owner copies again from the same window before takeover | The XFixes selection notification invalidated the snapshot. The newer text stayed available. |
| A new owner copies after takeover | Checking the owner before restoring preserved the new copy. |
| A new ownership request queues during an atomic restore | Reusing the temporary selection's timestamp let the queued request win. A separate control gave restoration a fresh timestamp. X11 then rejected the queued request with the earlier timestamp. |
| The clipboard originally has no owner | The temporary owner relinquished the selection at the end of the trial. |
| A conversion returns an INCR transfer | The bounded probe declined the snapshot and left the original owner in place. |

The probe used a short server grab around the selection check and change.
The conversions took place outside the grab. The X11 policy preserves a
newer copy and restores from a complete snapshot when the temporary owner
still holds the selection. The restoration receipt SHA-256 is
`9ed115909e99b6fe6f8285904cbad543836620215dbc621897f2dc763343be56`.
[X.Org selection ownership and timestamps](https://xorg.freedesktop.org/releases/current/doc/libX11/libX11/libX11.html)

The restoration experiment leaves physical button activation, incremental
and general-format transfers, persistence after owner exit, and native
Wayland behaviour open.

## Paste into native X11 editors

A private Xvfb experiment extended the ownership probe to a Qt 6.12.1
`QPlainTextEdit` and a GTK 3.24.52 `GtkTextView`. XTEST sent the four
Control+V edges in the order recovered from the pinned mapping engine.
The editors independently recorded the chord count, the insertion count and
the inserted bytes. The clipboard service used the same saved text, HTML and
binary formats as the restoration experiment. Each scenario ran three times
per toolkit, for 24 isolated trials.
[X.Org XTEST API](https://xorg.freedesktop.org/releases/current/doc/libXtst/xtestlib.html)

Both toolkits requested UTF-8 through a different X11 window from the focused
editor. X-Resource reported the two windows under the same X client in each
trial. An independent X client also requested UTF-8. Its conversion was
excluded from the editor's completion condition, including when it ran
between the chord and the editor's delayed request.
[X.Org X-Resource API](https://xorg.freedesktop.org/releases/X11R6.9.0/doc/html/XResQueryClientResources.3.html)

| Scenario | Observation in both editors |
| --- | --- |
| Standard toolkit shortcut | The service waited until the editor client deleted its converted UTF-8 property and then restored all three snapshot formats. The editor inserted the exact Unicode text once. |
| Toolkit paste scheduled 200 ms after the shortcut | The same property-based check waited for the later conversion. The editor again inserted the requested text once and the reader verified all three restored formats. |
| Restore immediately after the shortcut in the delayed editor | The editor inserted the old clipboard text. The shortcut completing did not establish that the editor had requested the temporary selection. |
| Focus switched before the chord | The focus check withheld the chord and left the original clipboard owner and formats in place. |

Property deletion establishes the handoff of the tested UTF-8 response. The
editor's independent receipt establishes insertion for these applications.
Other toolkits, clients that use a separate X connection, multiple conversions,
and cancelled or stalled requests need runtime validation before choosing the
production completion condition. The experiment exercised no peripheral and
used no live desktop clipboard. Native Wayland and the Rust runtime remain
open. The lab receipt SHA-256 is
`5ee172d300f0cb31aafa4e6782021c33e67f004a3b8e06d96f7263f9a38bc9f5`.

## Rust X11 lab

The optional `x11-text-paste-lab` feature implements the same transaction in
Rust using the workspace's existing X11 dependency. It checks focus and
held keys before sending the recovered shortcut order. It reads a bounded
clipboard snapshot first. It correlates the focused client with the UTF-8
requestor through X-Resource and waits for that requestor to delete the
converted property. The original owner can discard its content after the
handoff because the Rust process remains available to serve the restored
formats.

The lab refuses unsupported or incremental targets before taking ownership.
It restores its snapshot after a delivery timeout and preserves a newer
clipboard owner. The restored selection retains the temporary claim's
timestamp, which allows a queued newer request to take ownership. The lab
currently accepts up to 16 content targets and 64 KiB per target, with an
two-second deadline for snapshot conversions and a separate two-second
read deadline.
These are lab policy and do not describe the Synapse limits.

The example sends input to the currently focused X11 application. Supply
synthetic text on a private X server with an editor already in focus.

```sh
cargo run --locked -p razinux --features x11-text-paste-lab \
  --example x11_text_paste -- --consent < text.txt
```

The example keeps serving restored clipboard data until another X11 client
takes ownership. The lab example runs independently of the desktop and
resident. Physical button activation and native Wayland still need validation.

The independent Qt and GTK recipients verified one exact Unicode insertion
in the standard, delayed and initially ownerless trials. An independent
reader between the chord and delayed conversion could read the temporary
text while the completion check continued waiting for the editor. Text,
HTML and opaque 16-bit clipboard data survived restoration and a later
copy replaced the restored selection. In separate trials the example refused
a changed focus, a same-window copy, held keys, a side-effect target and
an incremental transfer without taking ownership. A new owner during the
paste retained its copy. A nonresponsive editor caused a timeout followed by
restoration. The 20-case Rust lab receipt SHA-256 is
`1c47a1513b0238fa5f6348137601de8b73b2771f625f148a621f00c51b624b6b`.

[Native KDE Wayland tests](naga-text-wayland.md) cover portal permission,
clipboard transfer timing and KWin's conditional restoration.

## Playing a saved assignment through the resident

With the `x11-text-paste-lab` feature, the normal `razinux` CLI can play
one saved Naga Pro side button assignment explicitly. The resident resolves
the exact profile, device, sideplate, button and layer from the selected
saved workspace generation. Macro and text jobs share one playback slot.

The worker prepares the X11 selection snapshot before the resident rechecks
the workspace revision and commits the paste. An edit during preparation
discards the pending text before ownership changes or input is emitted.
An independent worker remains available to serve the restored clipboard
after the job and its client finish. A resident thread with the same lifetime
as the worker owns its process supervision. This keeps the clipboard available
between jobs, including when a subsequent job snapshots the resident's own data.
[Linux parent-death signal semantics](https://man7.org/linux/man-pages/man2/pr_set_pdeathsig.2const.html)

Run the command from a private X11 test session with the intended editor
already focused and an imported profile saved in the resident's workspace.

```sh
razinux play-naga-text --profile 'Text Function unicode' \
  --plate 6 --button 1 --layer second --consent
```

With two saved devices matching the same button and layer, use `--device UUID`
to select the assignment. The desktop's physical trigger is still in
development, and the Wayland path remains outside this X11 feature.

The normal CLI, private session protocol and resident passed 12 isolated
trials with native Qt and GTK recipients. Tests imported the pinned Unicode
and multiline profiles through the CLI. Two successive runs reused the same
worker, restored the original UTF-8, HTML and binary clipboard data after
each client exited, and independently verified a later copy. During a
separate test a workspace update completed while the snapshot was in flight.
The resident cancelled playback and retained the original owner. A timed-out
recipient restored the snapshot, and a competing clipboard owner retained
its newer copy.

The resident receipt SHA-256 is `0f81fd510f01e1db0b80a51f40d4e65b0749d00f344184b3128c9cc083e97714`.
