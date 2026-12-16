# DeathAdder V3 HyperSpeed saved buttons

Import a DeathAdder V3 HyperSpeed Synapse 4 profile, then open the profile menu and choose **Edit saved settings → Buttons**. The saved editor shows eight inputs on each layer, including wheel up, wheel down, both side buttons and the sensitivity cycle button. It supports the recovered mouse actions, keyboard chords, media, sensitivity actions, click repeat, paired layer holds and supported linked macros. Saving keeps the profile unassigned. Import reports unsupported mouse and macro rows separately.

Profiles converted before button import was available can be reimported from the original Synapse 4 file to recover those assignments.

## Reference recovery

The replay used the pinned product 196 renderer and middleware listed in the [performance evidence](deathadder-v3-hyperspeed-performance.md#reference-artifacts). REA 6.7.0 recorded the renderer and middleware projection as `ev_07027bce25445788735e0650d14b3579e6dd5768c74ddf682d31c3a0cf9d6941`. All ranges are half-open UTF-16 offsets.

- The renderer's layout module 1368 `[105273,108717)` declares both ordinary wheel directions and the sensitivity cycle button. The layer filter `[4876977,4878454)` and table updater `[4879902,4881300)` reproduced the expected defaults and showed edits on their selected layer.
- Webpack resolved the original lazy editors. The replay registered the resolved chunks in offline Chromium, then executed their save handlers. Mouse authoring in `MapMouse.9fa88a7f.chunk.js` at `[4668,5241)` produced Forward and a repeat interval of 10 per second. Its availability handler at `[5342,6469)` offered mouse click repeat on the primary, secondary, wheel click and both side buttons. The wheel directions offered keyboard, mouse, macro, media and disable actions. The sensitivity cycle row's layout excludes the paired layer hold.
- Keyboard `[5223,6123)` and `[6307,7000)` authored Ctrl+C on Second-layer side back. The hold handler `[734,998)` authored matching Base and Second rows for side front. The media handler `[1882,2310)` authored Volume Up with the reference repeat flag. The sensitivity handler `[3730,4107)` authored cycle down. The Disabled handler `[715,888)` authored Disabled on the Base sensitivity button and Base wheel up.
- Macro playback choices at `[1533,2424)` offered Once, Repeat, Toggle, While held and Queue on the five press inputs. Wheel up and down omitted Toggle and While held. The sensitivity cycle button omitted While held. Macro save `[4259,4714)` wrote a Repeat-three link to the included key sequence. Razinux resolves that link and preserves its playback preference.
- Middleware alias `Bt [1559021,1559111)`, save task `Ht [1559111,1563469)` and writer `nn [1586766,1588447)` saved the authored rows and the selected macro. The Profiles reader verified the five checksummed profiles. The replay used in-memory profile storage with hardware application disabled. The renderer's host-action classification was outside this replay.

| Evidence | SHA-256 |
| --- | --- |
| Renderer replay | `40916e98b016ea8a3f021e8d7e1094b25c6e281ed929eeddeae02856c3385132` |
| Middleware writer and reader replay | `bc26fcd3b78792d60ae8e0d6e4e9b3d838d4370126797e129039635744cd8b9f` |
| [Five-profile import fixture](../../crates/razinux/tests/fixtures/deathadder-v3-hyperspeed-buttons.synapse4) | `4e31e9788ab7acd574df017dc9b1c36a74e8be25094960978a57398f4e34d0ec` |

The Rust workspace tests edit a Second-layer button, reopen the saved profile and keep its Base assignment intact. They also verify both defaults, both wheel directions, paired holds, repeat, media, the Ctrl+C chord and a linked macro. Live USB and receiver application, physical input and unimplemented host actions remain open.

The 1280 × 800 Linux desktop imported the edited reference profile through Profiles. The Buttons editor changed only the Second-layer secondary click from Forward to Back and restored Side front to Forward on both layers, releasing its paired hold. **Save to profile** committed both changes together. The private resident restarted with the expected buttons and the original Ctrl+C chord. It ran with devices disabled. Desktop receipt SHA-256 `42995a0cacb1c42d7e26b8ee63eb8e99af246a71097b59ba5c83b4c4bc677efb`.
