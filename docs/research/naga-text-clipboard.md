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

These experiments leave physical button activation, paste chord delivery,
incremental and general-format transfers, persistence after owner exit, and
native Wayland behaviour open.
