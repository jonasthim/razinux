# Wired Naga Pro random-colour Breathing

The Rust lighting lab now carries the Synapse colour sequence across
successive random Breathing cycles, including repeated colours. It applies
the [Basic engine startup fade](naga-lighting-startup.md) when the preview
starts and verifies restoration when it ends.

## Pinned reference

The [Breathing settings replay](naga-breathing-lighting.md) ran the
original Synapse 4 Lighting Engine 0.0.353, build 2610290805. Random
Breathing reached native action 33 as effect 5 with mode 1, duration
7,000 ms, no supplied colour stops and unlimited cycles.

REA 6.7.0 used Ghidra 12.1.4 to inspect
`RzLightingEngineApi_v4.0.55.0.dll`, SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`.

| Address | Recovered behaviour | REA evidence |
| --- | --- | --- |
| `0x18014bdf0` | Converts Windows wall time to Unix seconds. | `ev_c8c8f261dec76fafe5dbc20bca3438eef2dcf12b4f3d8d7895002a014e602e3f` |
| `0x1800651c0` | Rounds time down to a 1,800,000-second interval for the seed, sets its low five bits, and initialises the random effect's five gradient stops. | `ev_c0d12ed3f93334acd9a3a7866dba15ebd6ffd94dcc6715fe0a3b33f35f000d22` |
| `0x180069600` | Advances a 32-bit state three times per candidate, derives each channel, and retries when the three channels are equal. | `ev_6d467e4af509e82249fe5e84a3354319c1c4a2112995718c810d1b765c88f97e` |
| `0x180065570` | Chooses a peak colour at the start of each cycle and regenerates the gradient. | `ev_68af1396b9a13a699e39ddeefb11a0911e780d6df2d60bc53d0b0e04a613e95f` |

The state advances by multiplication and addition with 32-bit wraparound.
The routine XORs the state with itself shifted right by 16, reduces it
modulo 255, and maps each result into a channel value of 0, 128 or 255.
Its retry is scoped to an all-equal RGB triple. The observed sequence
preserved consecutive choices of the same colour.

## Native and Rust checks

One isolated Wine 11.23 probe called the recovered colour generator in the
unmodified pinned DLL. It supplied five seed states, including values that
exercise wraparound. It recorded the RGB choices and state after each of
120 accepted draws. The Rust vector test matches all those values.

A separate probe used only the normal native effect API and the pinned
wired Naga Pro manifest. It captured four full cycles with no physical USB
device or network interface. In the observed time interval the peaks were
`#80ff80`, `#ff00ff`, `#ff00ff` and `#80ff00`. The timer-aligned capture
contains 701 frames, including one startup black frame. The widest gap
between polls was under 10 ms. Rust reproduces the four cycles at the
measured 25 frames per second.

The original JS row sender was replayed against all 701 captured RGB
events. The Linux USB guest matched every report body and the transaction
sequence during one preview. It independently read the original mode,
brightness and effects after cleanup. Receiver and wrong-parent guests sent
zero feature reports. Production scheduling and physical output still
need validation.

[Seeded colour vectors](../../crates/razinux-protocol/tests/fixtures/naga-random-colour-seeds.json) ·
[Four-cycle fixture](../../crates/razinux-protocol/tests/fixtures/naga-wired-random-breathing.json)

Private evidence in `naga-random-breathing.uCy1h2in` includes the native
colour vectors SHA-256
`da72b665b758beef28d0a9a8f8966f88d44f792ae7bbee1fb567274ecf90a450`,
the rendered capture SHA-256
`cf3f71184af04950ca2851fd2a0d9e910298767e52cae8a9a3433ef2e329711b`,
and the original sender receipt SHA-256
`9d22c37fb2b0419ed6a9635edff3c1b6dcd06262eab2ed9ff3773f78d494511c`,
and the Linux guest receipt SHA-256
`e8ed5de9171378c1462eca3ef9cb71b0bf874e23a283d13b6fde3bd00c7507d7`.
