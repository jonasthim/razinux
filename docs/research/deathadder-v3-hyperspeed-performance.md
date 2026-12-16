# DeathAdder V3 HyperSpeed saved performance

Razinux imports Synapse 4 MOUSE exports with product number 196. In **Profiles → Import**, choose a profile, then open its menu and choose **Edit saved settings → Performance**. The CLI equivalent is `razinux prepare-synapse4-deathadder-v3-hyperspeed SOURCE PROFILE_NUMBER`. The converted profile stays unassigned. Unmapped entries are reported in the [saved button importer](deathadder-v3-hyperspeed-buttons.md).

## Reference artifacts

| Artifact | Version or scope | SHA-256 |
| --- | --- | --- |
| Product 196 middleware manifest | 1.0.1, build 2611250617 | `9bb2d765ca01004f88b29882e367ee65e1585a14ca37f44f1e99bd0907b622ec` |
| Middleware entry `main.fad72030547de09a20cb.js` | Product factory 4638 | `e422d8d926f54ca6b6f08da1f46396089442ba048e9308eb45eac77a316a36f8` |
| Middleware chunk `6120.66a75e7668784e0401a9.js` | Profile operations | `0d3436e2a0a510acfe644d04a19387047d92cbf10cab257c2aaf6c1a8409b357` |
| Product 196 UI manifest | 1.0.0, build 2610141505 | `260b2efdb78be27b21c11ba28746101c934053d098c938b1dfd8f0fe835942ab` |
| Renderer entry `main.0e46fc47.js` | Performance options and controls | `bb2a7191b78d156fe3c75b60357e3e6f2638573fb110388a4f8b0a5903f67ede` |
| Profiles entry `main.bceb4af9.js` | Checksummed profile reader | `decf7f8cd89446aab51c80fefb5c3053ae056285a0673692c58bc459a4027837` |
| Wired Windows driver installer | 24.0.3.0, `1532:00c4` | `921edb4fd18160c087fa4cec88d31b2387b855032ca34e9cfdad8825c6363e27` |
| Receiver Windows driver installer | 24.0.3.0, `1532:00c5` | `fc0586ea8cd4e3b82877cdae1e002233f49b4189eb7e53909732d754f76c9` |

REA 6.7.0 recovery `ev_d8a4c2217366ac7266b3f7409e692f188a6328406bb8686aeb01404e27d382ed` identified the middleware contract. The extracted driver INFs associate the separate wired and receiver product IDs with Windows interfaces. Linux transport, identity and firmware behaviour need independent physical evidence.

## Recovered behaviour and replay

Ranges below are half-open UTF-16 offsets in the pinned assets.

- The product factory at `[146704,152469)` declares a 20,000 DPI middleware default limit. The performance renderer at `[4382156,4383005)` uses 100–26,000 DPI in increments of 50. The middleware writer and Profiles reader preserved a stage at 26,000 × 25,950 DPI in the replay. Razinux uses the renderer's saved-profile range, which agrees with Razer's advertised maximum. [Razer specifications](https://www.razer.com/gaming-mice/razer-deathadder-v3-hyperspeed)
- The middleware DPI writer `mt` at `[1536609,1538536)` preserved active and hidden stages, a disabled stage bank and each stage's separate-axis flag. The renderer's `toggleY` at `[4915801,4916205)` updates the selected stage. Turning off separate axes makes that stage's Y equal its X. Isolated execution of that handler changed only the selected stage and kept the hidden stage intact.
- Polling writers `Nt` at `[1549517,1551611)` and `Rt` at `[1551611,1552440)` preserved separate wired, wireless and in-game rates. Standard wired and wireless options were 125, 500 and 1,000 Hz. The renderer includes 2,000 and 4,000 Hz for enhanced wireless modes and 8,000 Hz when the upgraded HyperPolling receiver is supported. Import preserves the configured wireless rate. Live hardware needs its own capability checks.
- The rotation writer `jo` at `[1673410,1673775)` preserved −44° both enabled and disabled. The renderer at `[4950209,4951742)` offered −44° to 44° in one-degree steps.
- The curve writer `Yo` at `[1673775,1674192)`, apply routine `gi` at `[1863268,1864637)` and sampler at renderer `[4941714,4942105)` produced Classic, Natural, Jump and Custom states. An enabled edited Custom curve produced 250 Float32 samples across 32 mocked submessages. Disabled Custom retained its points and samples. Pending Custom carried no samples. The profile writer `nn` at `[1586766,1588447)` wrote them and the checksum reader reopened them.

Two identical isolated browser replays produced the [seven-record regression fixture](../../crates/razinux/tests/fixtures/deathadder-v3-hyperspeed-performance.synapse4), SHA-256 `3732a4732a06539d1d3e0ce6e3df925fb9f38392d86c67148ac757e37d7f226d`. The pinned profile operations ran with inert hardware methods. That replay establishes saved settings behaviour. Physical write, readback, receiver negotiation, live assignment application, supported firmware and cursor-response equivalence remain open.

## Razinux desktop verification

The stock Linux GUI imported the high-DPI record through the normal 1280 × 800 Profiles dialog under X11. The saved Performance page opened stage 5 as 26,000 × 25,950 DPI and kept the 8,000 Hz wireless preference. Turning off **Separate X and Y** changed only stage 5 to 26,000 × 26,000. The SQLite snapshot stayed at the original generation until **Save to profile**. After a private resident restart, the new snapshot matched the expected settings, including the hidden stage, the other axis modes, the two in-game polling rates and the Rotation preference. The resident ran with devices disabled. The same saved editor also supports [in-game polling edits](saved-in-game-polling.md).

The desktop receipt has SHA-256 `0dec0ee8016fd0a9ce39bc68c0a4eeeda16845112c332629c007f348c8497c8a`. The stage-axis handler replay has SHA-256 `381e1b7fa7df830b2a39fd288b9f52a4cb62d86f1075e82c1e933369966f5d02`.
