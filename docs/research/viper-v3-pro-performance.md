# Viper V3 Pro saved performance

**Profiles → Import** reads Synapse 4 product 192 files as unassigned
profiles. The preview shows the selected DPI stage, the wired and wireless
polling rates and any saved in-game polling preference. Open
**Edit saved settings → Performance** to change the ordinary rates or the
visible DPI stages. Saving those edits preserves the in-game values and the
hidden stages. The CLI equivalent is
`razinux prepare-synapse4-viper-v3-pro SOURCE PROFILE_NUMBER`.

## Pinned reference

The official product 192 middleware manifest version `1.0.1`, build
`2611250618`, matched the retained catalogue copy at SHA-256
`fd048fd654f49bfeae881aa1a8501805984459b62769ed867ba691db5feba20a`.
The renderer manifest version `1.0.0`, build `2610141505`, has SHA-256
`2132f73fa0bc5f445721ad9ac64002c2c66892b40578084f853a9f8667dad41b`.
The middleware declares USB control interface 00 and the linked receiver
product 193. [Middleware manifest](https://apps.razer.com/synapse/products/192/mw/manifest.json) ·
[Renderer manifest](https://apps.razer.com/synapse/products/192/ui/manifest.json)

REA 6.7.0 recorded the renderer and middleware projections in
`ev_044cbc764c8c82a2bce2b0061f67d94426bf77e439f8ebf2c7bca01a779379a2`.
Ranges are end-exclusive UTF-16 offsets.

| Artifact and SHA-256 | Recovered ranges |
| --- | --- |
| Middleware startup `main.d1a6a2118db9b7fe48c6.js`, `04b08e41b263ec07f004dc84c9e5307b6a8647a7c4afd8fd06f94ac90559861b` | Product factory [146704,153206) |
| Renderer `main.a2fba6dc.js`, `4550639fbf408e7aca187ad1e8fb2cd25ba1408597a7c43daa40a1d50c747b4f` | Product options [4412292,4413121), wired rate list [4413404,4413454), 8 kHz wireless rate list [4413602,4413703) |
| Middleware `6120.afd8578f3022e79f22ae.js`, `b761635b4cc196947539194c7c1ac130eeaaa95ab55f997daa1a91c15b655106` | DPI save [1536609,1538536), polling save [1549517,1551611), in-game preference save [1551611,1552440), game-transition dispatch [1552440,1553722), profile writer [1586766,1588447) |
| Profiles reader `6360.49064bb7.chunk.js`, `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` | Reader and checksum verification [180785,181823) |

## Measured profile behaviour

Two isolated Chromium runs executed the original product factory, storage
tasks, writer and Profiles reader. They reproduced six profiles within one
export, covering stock DPI, wired and wireless changes, a hidden stage,
disabled stages, and enabled and disabled in-game polling. A high-rate
record retained a 35,000 × 34,999 DPI stage, 1,000 Hz wired and 8,000 Hz
wireless ordinary polling, and 500 Hz wired and 4,000 Hz wireless in-game
polling. The disabled in-game record retained its two configured rates.

The renderer declares a 1 DPI increment and the middleware factory advertises
50. The writer and reader preserved the non-multiple axis value in the
replay, so Razinux accepts 1 DPI increments in saved profiles. The 8 kHz
wireless list is an upper bound for supported reference configurations.
Actual rates and quantisation depend on firmware and connection.

For the in-game record, the original task queued 500 then 1,000 Hz on the
simulated wired game start and stop. It queued 4,000 then 8,000 Hz for the
simulated wireless pair. The scheduler was inert. The capture establishes
queued settings without sending a report.

| Evidence | SHA-256 |
| --- | --- |
| Reference replay | `c5605473e8fac6a28797164b6807b957a9a0daa58e9ba13b3c9bffdea41f0963` |
| [Synapse 4 export fixture](../../crates/razinux/tests/fixtures/viper-v3-pro-performance.synapse4) | `37abbec54a60b0b9bda209d398ae68944f4bb30e9dae4686b5250eee0a8c0e38` |
| Native desktop acceptance | `867e80ea284cf706186034d28ea06b845a278e7ebd2bd49b7e3b7068dec2f535` |

The Linux desktop test imported the high-rate record with devices disabled,
changed ordinary wireless polling to 2,000 Hz, saved it and compared the
entire workspace after a resident restart. Synapse on a physical Viper V3
Pro, Linux control-interface admission, assignment support and physical
polling behaviour remain open. Linux game events have a separate runtime
acceptance task.
