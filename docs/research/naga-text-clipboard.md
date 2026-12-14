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

The test directly calls the writer and reads the clipboard. Physical button
activation, delivery of the paste chord, clipboard restoration and native
Wayland behaviour still require separate validation.
