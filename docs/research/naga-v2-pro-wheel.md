# Naga V2 Pro saved wheel settings

In **Profiles → Import**, choose a Synapse 4 MOUSE file for product 167.
The preview shows the selected wheel mode and whether the active custom
mode uses linked directions. Import preserves the wheel preferences, DPI
stages, wired and wireless polling rates, and brightness in an unassigned
profile. `razinux prepare-synapse4-naga-v2-pro SOURCE PROFILE_NUMBER`
prepares the same profile at the command line.

The importer reports skipped button rows, including rows for each sideplate.
It retains browsing application names and paths as saved data. Quick effects,
sleep lighting, low-power behaviour, physical wheel writes and browser
integration need separate support.

## Reference evidence

| Original artifact | Version or function scope | SHA-256 |
| --- | --- | --- |
| Product 167 middleware manifest | 1.0.0, build 2611130638 | `a351e2da1d014e89a3d45242a656c277974d0bd603ba529b925d64bf77fc4f12` |
| Middleware `main.1aa0156ace0044792ebd.js` | Factory 20783 `[235827,256707)` | `860536234caba8bf840d3f7fc7dbfc828a809866c791aeef79a885d2cb6c9920` |
| Middleware `763.5faeb72e96d4b11b6951.js` | Wheel saver `go` `[1673059,1676258)`, profile writer `nn` `[1608572,1610253)` | `eac70267215e9123b3beab219a1c468e988664e099428bd2ba52c4cd6a3d7fcd` |
| Product 167 UI manifest | 1.0.0, build 2610141505 | `5a62a6372672db0503784c8363b04d232b3dc8bb3ce621ed63bb02a3504ed9f5` |
| Renderer `main.14812bab.js` | Stage reducer `[4678031,4679742)`, option reducer `[4679923,4681668)` | `85e1d5ec09ce2858edc90d7e190a8882fb1ea2044f08b62862da75d65b6ebf1d` |
| Profiles `6360.49064bb7.chunk.js` | Profile reader `[180785,181823)` | `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` |

Ranges are half-open UTF-16 offsets. REA 6.7.0 recorded the original wheel
functions and product factory in
`ev_97da3abb1f6920c084d56d64d02a8f3f2fdfd8e756dc82e3c06e0c59c342881c`.
The middleware manifest and entry were retrieved again and matched the
retained pins. The renderer entry came from the pinned product index.
[Middleware manifest](https://apps.razer.com/synapse/products/167/mw/manifest.json) ·
[Renderer manifest](https://apps.razer.com/synapse/products/167/ui/manifest.json)

Two isolated Chromium replays loaded the pinned middleware factory and
ran the original renderer reducers, wheel saver, writer and Profiles
reader. A local harness supplied reducer actions and kept hardware
application disabled. The six records cover stock, Distinct with the
saved acceleration flag, active independent Custom, an inactive linked
Custom curve, cycling down from Standard, and browser detection with a
saved application entry and high-resolution scrolling enabled. The reader
returned the exact stored wheel objects. Substituting another record's
checksum caused the reader to skip that record and report a warning.

Stock enables five wheel modes for cycling. It also retains an inactive
Custom mode with settings for each direction. The custom renderer slider
at `[5117750,5118240)` declares integer tension 0–100 and step counts 8–96.
The independent test record saves tension 0 and 100 and step counts 8 and
96 in opposite directions, along with distinct curve points. The wheel
saver preserves the acceleration preference after leaving a mode that can
use it. The renderer's option at `[5102960,5103230)` enables that control
for Smooth mode. Linux wheel motion, browser detection, physical output,
firmware, receiver, Bluetooth and the installed Windows UI are separate
verification steps. The only Razer device in the Linux observation was
the wired original Naga Pro `1532:008f`.

[Six-record export fixture](../../crates/razinux/tests/fixtures/naga-v2-pro-wheel.synapse4)
SHA-256 `74d92fd27fe7f42d2fe137bd6ae8def6362f04a2a87cfaab371b0078c732e148`.

The native 1280 × 800 Linux desktop selected the independent Custom record
from the full export and imported it with devices disabled. The preview
showed both saved polling rates and kept the mouse unassigned. The private
resident reopened the exact same workspace after restart, including both
custom directions. Desktop receipt SHA-256 `7a0dad267ed32ea2f201c41caaa7789437cc227652c7bb055aa6938ba8ed2b83`.

## Profiles exported after dragging wheel points

REA recorded the original wheel editor in
`ev_f36d774fdc2b663640dd3dbf2b251e17a4b93e6e08c0439ad7c86bc5ffbc39d4`
from the same renderer above. This replay mounted browser canvases and
executed the projected renderer handlers with local profile state. It
used the renderer's drag and save callbacks before invoking the original
middleware saver, profile writer and checksum reader.

| Renderer function | UTF-16 range | Replay |
| --- | --- | --- |
| Mode selector | `[5099084,5101227)` | Enabling a mode leaves the selection. Turning off the selected mode advances to the next enabled mode and wraps. The last enabled mode stays enabled. |
| Ordered stage list `GS` | `[5094066,5098035)` | Moving Distinct past Smooth keeps Distinct active and stores the new order. |
| Canvas `kS` | `[5105779,5113070)` | Moving a point adds its identifier at export. Linked coordinates mirror across the 520-unit canvas. Independent edits keep the other direction's shape. |
| Custom panel | `[5113552,5118889)` | The original save preserves independent tension and step values. Linking during an unsaved slider edit can temporarily leave the values unequal. A subsequent linked slider edit updates both directions. |

The Rust importer keeps the point identifiers on edited curves. Default
curves can omit them. Two replays produced the same three exports, which
cover an independent wheel edit, a linked mirror and reordered wheel modes.
The original reader preserved each ordered list and curve. The Rust
regression reopened the same curves and order after saving the workspace.
The [three-record export fixture](../../crates/razinux/tests/fixtures/naga-v2-pro-wheel-editor.synapse4)
has SHA-256 `e625e5bafb8e1bfc755f92a854b9231152b4929fe24ca96626e90ba07cebe86c`.

The native desktop also imported the renderer-edited independent record
with devices disabled. The workspace retained both curves, their point
identifiers and their direction-specific values after the resident restarted.
Desktop receipt SHA-256 `5dba26ffc0193d4a39dd7a936abcc4d2d9b366e13e430594a3c0f48e285b25d1`.

## Edit the saved wheel settings

In **Profiles**, open the imported profile menu and choose **Edit saved
settings → Performance → Edit wheel…**. Select an enabled mode, use
**Cycle** to include modes, and use **Earlier** and **Later** to arrange
cycling order. Turn on and select **Custom** to edit the curve. **Scroll
up** and **Scroll down** select a direction when the directions are
independent. Drag a point or use its X and Y fields. Tension and steps
accept the captured integer ranges. Linking directions mirrors the Up
curve across the canvas.

**Use settings** stages the dialog changes. **Save to profile** on the
Performance dock commits the staged settings. **Cancel** closes the
editor without staging and **Discard** clears the staged edits. Browser
and high-resolution options are saved preferences. The desktop has no
browser detection runtime or wheel hardware application for this model.

The Rust regression checks sixteen captured pointer movements against the
original reference coordinates, including horizontal mirroring, drag
bounds and neighbour adjustments. A separate workspace regression checks
mode order, last-mode protection, draft validation and reopen after save.
[Pointer movement fixture](../../crates/razinux/tests/fixtures/naga-v2-pro-wheel-gestures.json)
SHA-256 `c16165f277961b73d55850886d69d046dbfd98cc51145e1ada84c3a3e155bc01`.

The native 1280 × 800 desktop imported the reference Custom profile, staged
and discarded one Down edit, then changed Down to 48 steps and moved its
midpoint to Y 200. Only **Save to profile** advanced the workspace generation.
The same Down settings reopened after a private resident restart, with the
Up curve intact and devices disabled. Desktop receipt SHA-256 `898c3ce4db0e6e88d5c2e4b12f98635ad8a0acad75e963ca07ac5caf7b94330c`.

## Edit saved browsing applications

In **Performance → Edit wheel…**, turn on **Browser detection preference**
and open **Applications**. Add a Windows `.exe` path or remove an existing
entry. **Use settings** stages the list, and **Save to profile** commits it
with the other wheel preferences. **Discard** clears the staged change.
Turning detection off hides the Applications tab and keeps the saved list.
These entries are Windows profile data. Applying the browsing flag from
Linux foreground changes still needs a Linux application association and
live device validation.

The current product 167 manifests matched the pinned UI build 2610141505
and middleware build 2611130638 in the reference table above. REA 6.7.0
parsed the application picker, row removal, options reducer and middleware
writer projection as evidence
`ev_3c6aaf22e0674d11de0236564bce4a03909f08352f6335834236aea2c7cc11b8`.
The original UI `main.14812bab.js` ranges are UTF-16 offsets with an
exclusive end.

| Original source | Observed behaviour |
| --- | --- |
| Picker callbacks `[5102171,5102813)` | The picked path supplies the display name. Its final backslash-delimited component loses the first lowercase `.exe`. Duplicate checks fold case and remove ASCII spaces from both path and name. A duplicate path or an already listed name blocks the add. |
| Row removal `[5105207,5105330)` | Removes the selected row while preserving the order of the other entries. |
| Options reducer `[4679923,4681668)` and middleware saver `go` `[1673059,1676258)` | Dispatches the edited list and persists it with the active wheel preferences. Turning detection off retains the entries. |

Two isolated Chromium replays ran the exact callbacks, options reducer,
middleware saver, profile writer and Profiles reader. The harness supplied
the Windows file picker and icon replies. The cases covered a duplicate
path with different case and spacing, a duplicate name in another folder,
uppercase `.EXE`, a non-ASCII name, a cancelled picker and removal. The
writer and reader agreed on the remaining list after detection was disabled.
The replays issued zero physical USB operations. Installed Windows desktop
behaviour still requires separate observation.

Razinux accepts one path at a time and retains the original path and display
name. It validates executable text and uses the existing workspace limits for
the saved list. The Rust regression
runs the eight captured edits through the saved model, reopens the workspace
and verifies the same list. The [reference edit fixture](../../crates/razinux/tests/fixtures/naga-v2-browser-list.json)
has SHA-256 `8ff2e9cdac898fff00c603e8818c9e68799e3fc656d272f25cd1fa306cbeeaa9`.
The private replay receipt has SHA-256
`4f1756ad3f4a6f9115099e8d435e419486c6b32eac7ab960967f667db5cd23d3`.

The native 1280 × 800 Linux desktop imported a profile with one browsing
application, added a new one and refused a duplicate. It discarded the
first draft and verified that the workspace was unchanged. It then removed
the imported entry, saved the replacement and reopened the same list after
restarting the isolated resident with devices disabled. Desktop receipt
SHA-256 `1e69af96cc27445e5cc2260f2a047d2bb434bdb74c4f523ea96463012cdbd1fd`.

## Linux window classes for browsing mode

With **Browser detection preference** on, open **Applications → Linux**.
Add or remove a Linux window class, then use **Use settings** and **Save to
profile**. Changes are staged until saved. The **Windows** list still holds
the paths carried in Synapse profiles. Each list retains its entries when
detection is off.

Synapse's [foreground worker](naga-v2-pro-haptic-wire.md#browsing-mode-and-foreground-applications)
uses the active profile and a Windows executable name. On Linux, the policy
uses the compositor's literal window class. Existing measurements establish
that [KWin](linux-foreground.md#observing-the-rules-class-in-kwin) and
[X11](linux-foreground.md#x11-foreground-observation) can report the class
independently of a desktop entry, title or process name.

A fresh private Xvfb and Fluxbox observation focused two windows owned by the
same fixture. The classes were `RazinuxBrowser` and `razinuxbrowser`. The
second window then changed its class to `RazinuxÉditeur` while retaining the
same active window ID. Closing both windows returned the zero-valued EWMH
active-window property. The capture used an isolated display with no HID
nodes. Its SHA-256 is
`6fcaefbee388002fae7579d55897324ed322149a7398bafb627e1db117724f09`.

The Rust policy matches an explicitly saved Linux class exactly and
preserves case. An observed unlisted class or no active window resolves to
browsing off when detection is enabled, including when the last Linux
entry is removed. These identity rules are Razinux policy, grounded in the
Linux desktop observations. The
[observed class fixture](../../crates/razinux/tests/fixtures/naga-v2-linux-browser-classes.json)
has SHA-256 `6b4a19ce71d0dcc8a87c7b6ad032d57a04251518097c55704d669d7cafc4b246`.
The 1280 × 800 isolated desktop test confirmed duplicate rejection, removal,
discard, save and reopen with devices disabled. Imported Windows entries
survived those edits. The desktop receipt has SHA-256
`8fec5d475bc2ca5f5dcb7ca64afb229c17dba392b15dd60a2d08b00d158120ff`.

### Resident browsing decision

`razinux service focused-wheel-browsing` returns a JSON observation for the
active saved profile. A resolved result lists its saved wheel entries and
the desired browsing flag for each. Entry IDs refer to the profile records.
A physical wheel still needs verified attachment and readback.

The resident starts its Linux foreground observer when an enabled wheel
entry in the active profile has at least one Linux class. This works with
**App switching** off. Empty Linux lists resolve off and need no desktop
observation. An unavailable observation for configured classes stays
unavailable, while a confirmed empty focus resolves browsing off. Disabling
the preference removes that entry from the focus decision. The separate
profile-rule preview never becomes the active wheel profile on its own.

Using the active profile follows Synapse's `Zn` worker in product 167
middleware 1.0.0 build 2611130638, chunk SHA-256
`eac70267215e9123b3beab219a1c468e988664e099428bd2ba52c4cd6a3d7fcd`,
REA `ev_edfe8b122f51a67c799759e840ca366be6f903e5888a9d72845099c4d3b6c2a6`.
The [reference replay](naga-v2-pro-haptic-wire.md#applying-the-global-browsing-flag)
separately exercised the focus and preference-save paths. This resident
operation previews the focus decision. The compositor class association,
empty-list handling and unavailable state are Razinux policies. Live
application will also need explicit routing and a separate verified
preference-save clear path.
