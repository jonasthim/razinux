# Naga Pro profile macro links

`razinux prepare-synapse4-naga SOURCE PROFILE_NUMBER [TEMPLATE DEVICE_ID]
--with-macros` includes the macros assigned directly to the mouse in the
selected Synapse 4 profile. It writes one Razinux profile bundle to standard
output. Open the saved bundle through **Profiles → Import**. The command
without the flag prepares the wired performance settings alone.

Without a template, the bundle saves the wired performance fields and macro
links as an unassigned mouse entry. The current source supports an explicit
local assignment to a wired Naga Pro.

The bundle preserves the main buttons and each two-, six- and twelve-button
sideplate separately, with base and second-layer assignments kept apart.
Several buttons can share one imported macro and retain different playback
options. In the desktop app, **Profiles → Import** also accepts the original
`.synapse4` file. The preview shows the number of saved macro assignments.
If the source links cannot be resolved, it shows **Skipped** with the reason
and still offers the wired performance import. The existing active profile
stays selected after importing a profile under a new name.

Select the imported macro in **Macros** to see its saved button and layer
under **Assigned to**, even when the profile is inactive. Hover over a row
for the profile, mouse and playback option. These saved rows describe the
import. Physical assignment editing and playback from these buttons remain
open.

## Changing a saved macro link

In the development desktop, open **Profiles → Edit saved settings →
Buttons** for a profile containing a saved macro link. Choose another
saved macro in the assignment dropdown and select **Save to profile**.
The link keeps its button, sideplate, layer and playback option. The
profile can be inactive or unassigned. The editor supports the direct
links from the [pinned profile replay](#reference-and-replay).
Saving or discarding a draft resolves the pending assignment before its
selected macro can be deleted.

A source-built 1280 × 800 X11 trial changed the Second-layer first link
on the twelve-button plate from Recorded keys to Recorded pointer. The
other three links and both macros survived the edit. The changed link
kept its seven-repeat playback setting after restarting the resident.
Staging and Discard left the stored revision intact. The trial used
private storage and isolated input. Receipt SHA-256
`5939dfcb75127e93c2ebcd914b576ea800e75b4ce23856486767431d5ce6e554`.

## Assigning a saved side button to a macro

REA 6.7.0 recorded the product 143 UI build 2610141010 macro editor in
`ev_9c9111abf1452bf32fcfa02200041ba5d5e7c406db62081b17917dd1d3a42a04`.
Module 82508 in `MapMacro.5f8339f4.chunk.js` sets the initial editor
selection at [5174,5544) and emits the assignment at [4277,4733).
The chunk SHA-256 is
`8611acb0c396387d8182a3ce8069ce2b4a8560411c9f25ac22f3023f3facd99c`.
The pinned UI main bundle supplies the playback options and converter at
[4317318,4317637) and [4317783,4317864), respectively. The reducer and
middleware save task use the same path as other sideplate assignments.
[UI and middleware pins](synapse4-profile-files.md#changing-a-saved-mouse-action-to-a-key)

Two isolated editor runs replaced saved keys, turbo clicks and Disabled
assignments with standard macro links on both layers of all three Naga Pro
sideplates. They emitted `Once` for the default playback option. The saved
record also carried a count of two. The [reference formatter](#reference-and-replay)
emits one repeat for `Once`. Two isolated Chromium runs passed all 36 rows
through the pinned reducer and middleware save task. They recovered the
selected macro, input and layer and kept the other rows intact.

Razinux offers the workspace's saved macros in the side-button assignment
dropdown. Saving a new link replaces the prior key or mouse action and keeps
the original plate and layer. New links store the `Once` playback option.
Retargeting an existing macro keeps its playback setting. The physical button
path and delivered playback still need hardware acceptance.

An isolated 1280 × 800 X11 trial started with a workspace seeded by the
packaged alpha.46 resident. The development editor assigned the same saved
macro to a Base-layer click and a Second-layer key on the six-button plate.
Discard preserved the workspace revision. Saving preserved the other rows
and recovered both `Once` links after resident restart with devices off.

| Private evidence in `naga-saved-macro-assignment.nSguOdK2` | SHA-256 |
| --- | --- |
| REA export | `f20e8a6425e04db572f3c545c5944a9947f84e902148063ed9d498dc6165a291` |
| Editor replay | `39d0d9b40fb8eeb866a486a110e5822ebd7c09a3e0c8df8dda2dbf9652ccc084` |
| Reducer and middleware replay | `1d91f1dced8c33f230f6a74fce0e4cbf92e1ed9220537763540f3546889d2211` |
| Isolated Razinux desktop receipt | `ca89167ee529ad9f9e6938bd086fee0dcff85577fd1902844a0d490d54885814` |

## Assigning an imported profile to a wired mouse

After importing a profile with one Naga Pro entry, right-click its card in
**Profiles** and choose **Assign wired Naga Pro**. Shift+F10 opens the menu
on a focused card. The menu lists the control interface paths when multiple
wired Naga Pro mice are connected. The card displays **Assigned** after the
workspace save completes.

The CLI command `razinux assign-naga-profile "Profile name"` supports the
same assignment. Use `--device PATH` to select interface zero from
`razinux hid-devices` when several wired mice are present. Both entry points
read the selected mouse's [identity key](naga-connection-identity.md#wired-identity-through-the-resident)
and save against the loaded workspace revision. Reassigning the same mouse
keeps the existing revision.

DPI, polling and macro links stay on the imported profile entry. The stored
target is local to the workspace. Portable exports and imported bundles
keep the settings and omit the device identity. Applying performance
settings and playing macros from the hardware buttons remain in development.

An ordinary-user Linux run assigned the four-link test profile to a real
cabled firmware 2.1 Naga Pro. The target matched the independently hashed
archived wired reply. A missing path left the workspace revision unchanged
and made no device request. A second assignment preserved the workspace
revision. Restarting the resident preserved the target and the 1280 × 800
X11 desktop displayed **Assigned**. The worker sent only the mode and serial
queries on both reads.

| Private evidence in `assigned-naga-profile.340jRDJq` | SHA-256 |
| --- | --- |
| Native assignment and restart receipt | `eeb9af5273c6e4aa075cf6b51bfe22bf8647fdae5c867dade6c70de367bfecca` |
| Assigned profile desktop screenshot | `391e52f3d4efe697edef05cdfa10952c15e7908be9cff3073ecf3d7f1ae53e03` |
| Native request header trace | `31d6e28d709a7b086193f7b7fb536f32d8458b7791ae74dc6869bdaab5ebe797` |

On the same Linux system, mouse and keyboard interaction in the native
desktop each saved the assignment through an isolated resident. In each
run the open menu caused no HID query or workspace save. Selecting the
mouse sent four read-only queries. Restarting the resident preserved the
target, and the desktop showed **Assigned** at 1280 × 800.

| Private desktop evidence | SHA-256 |
| --- | --- |
| Mouse interaction receipt in `desktop-naga-assignment.PfLq5L5j` | `fdf1115d39deb1340fa1754af12f967eca532df93d22da683f1e8a5a3c143945` |
| Profile card menu screenshot | `1331fb16410bad49c850c2e61f3918a5d9e472c582ae76317a899175af539d24` |
| Keyboard interaction receipt in `desktop-naga-assignment-keyboard.UIEr9MzM` | `0df0717471c5f73e2b1a943791516cc04b01d2c09e2be74daa57f73eca35ed36` |

### Comparing saved and observed performance

**Read performance** reads the normal stage bank and the reported profile 1
polling rate. When the active profile has an assigned import, the desktop
also reads the selected wired mouse's identity. It displays the saved active
stage and polling rate only when the digest matches the local profile target.
The ordinary device readout remains available if identity cannot be confirmed.

The DPI lab editor offers **Stage saved DPI** for a valid imported bank
with one to five visible rows. Its preview shows the full staged bank,
including the selected stage and separate X and Y values. The reported
bank must have consecutive row IDs and zero Z values. The polling lab
editor offers **Stage saved rate** when the requested rate is among the
returned profile 1 capabilities. Each button fills one ordinary draft.
A second lab operation can be staged after the first draft is discarded or
applied. The existing Apply actions still own write admission and readback
verification.

The Linux run on firmware 2.1 displayed saved stage 3 at 1600 × 1650 DPI
beside a 1600 DPI device readback and displayed the saved and observed
500 Hz rates. Reading made eleven getter requests and left the workspace
revision unchanged. The lab tests verified that a staged full bank
does not overwrite a manual draft and rejects an out-of-step axis value.
The reference replay and protocol tests cover a changed active row, split
axes and one through five rows. Physical writes for imported profiles
remain unverified. [Normal DPI bank evidence](naga-read-state.md#split-axis-bank-replacement)

The desktop regression runs both lab editors against software providers in
an isolated resident. A second same-model USB connection reports a
different identity and offers neither saved draft. On the matching
connection, staging and discarding call neither writer. Each explicit
**Apply to device** sends one draft through the resident and updates the
desktop from the confirmed provider reply. The simulated DPI edit replaces
five coupled rows with three split-axis rows and moves the active stage from
3 to 2. The saved workspace keeps its original revision. The test replays the measured USB parent and interface
shape. Its changed replies are simulated.

| Private evidence in `native-saved-naga-performance.mp2KEul2` | SHA-256 |
| --- | --- |
| Native performance comparison receipt | `8e9a6c1aa9c8e95f15e0bcae27c76b1c50fac51d5102cbc45fca1bccde5ee547` |
| Performance screenshot at 1280 × 800 | `b8f76b8778984dabbc793aab6e30d6f2fc5a290cd094c02d7050b91506e92f91` |
| Physical feature request headers | `432f398e29d6f4618e20b923552007737bccde55c8660d3658e0552b426ae9e4` |

## Restore a saved button's default

In **Profiles → Edit saved settings → Buttons**, open a button's macro
assignment and choose **Restore defaults**, then **Save to profile**.
The saved profile keeps the macro in its library. The edit restores that
button on the selected layer and selected sideplate. For example, the first
button of the two-button plate becomes Forward, and the first button of the
six- and twelve-button plates becomes Key 1. This changes the saved profile
without writing to the device.

REA 6.7.0 recorded the renderer, default editor and stock lookup in
`ev_1a4a4c1916d42a67f1bc6bf5369523e087beeceabc7b9b34fba9282543aebafa`.
The product 143 UI build `2610141010` uses `[5284,5718)` of
`MapDefault.33f727ba.chunk.js` (SHA-256
`3699d72de59c0ee5f9622370603f404d0cda1e6d25b9201c88623b9820a10076`) to
emit a default row. Chunk `107.321452ef.chunk.js` (SHA-256
`fe6519b82fb6128c36761800c703818a02d7093d8e47829ddefd6c00532dab92`)
applies the row in `[45773,48596)`. The UI main bundle selects the active
mapping list in `[135016,135272)`. The stock assignments are in
`[15604,25435)` of the pinned middleware main for build `2611161215`.
The [UI main and middleware hashes](synapse4-profile-files.md#preserve-main-control-assignments)
and the stock assignment evidence are recorded with the profile importer.

An isolated Chromium replay ran the pinned editor and panel commit with
an authored macro on each layer. Twelve cases covered the main button
list and all three sideplates. Each removed the selected macro override
and retained the opposite-layer macro and another assignment. The stock
records resolved the same input IDs to their original mouse or keyboard
actions. The private receipt `naga-macro-default-reference.mO08mvxW/commit-twelve-cases.json`
has SHA-256 `770df4122e4518a62a78025d3853c4c7df5ebcb5032c4257a851c70568235de1`.
The replay used fixture editor state. The installed Synapse interaction
and hardware remapping remain unverified.

If that button is Disabled on the opposite layer, **Restore defaults**
stages its stock assignment too. Both layers show the staged values before
saving. **Discard** restores the draft to the saved profile.

A ten-case replay supplied an opposite-layer Disabled override on five
inputs across the main controls and all three sideplates. The reference
panel removed it along with the selected macro and retained an unrelated
assignment. The stock wheel tilt kept scroll up and its 50-per-second
repeat. REA 6.7.0 recorded the same pinned ranges in
`ev_b9e559e08403f08a9c9c9532897c7309e3554541ad067a6e9d3edfeb5b381db9`.
The private receipt
`naga-macro-default-disabled.rI5hQaqe/commit-opposite-disabled.json` has
SHA-256 `e1b274b67f6958543847a13eb5861d5e0e362ec3aff6cde8de536d329af5a9fa`.

The Rust regression checks both staged rows in the saved Buttons view,
discard, save and preservation of an unrelated Disabled assignment. A
separate draft check exercises the stock wheel tilt repeat when an
opposite-layer key override was changed to Disabled in the draft.

## Reference and replay

The product 143 middleware build 2611161215 supplies the stock input rows
at UTF-16 offsets [15604,25435) in `main.bee4eb8d6801f212d751.js` and the
profile import task at [623175,627758) in `7846.f61ac09d901526264e32.js`.
REA 6.7.0 recorded the default rows and import task in evidence
`ev_fccfa1545576b5a82beb46ff7c64c6de3ad49c8dff4af695a4c647b8c5504ee4` and
`ev_89fd77aca1bd1612e7e6fc8c6118c7753e427d3b697746f66780ccff47896bc8`
respectively. The blob hashes are in the linked artifact inventories.
[Stock mappings](naga-button-assignment.md#software-mapping-by-sideplate) ·
[Import task](synapse4-profile-files.md#recovered-file-contract)

The same middleware version's playback formatter is module 13964
at UTF-16 offsets [96235,96753) in `432.49ac3b674c20fff352d7.js`, SHA-256
`98f883ea364dd49b2156e3772cf1c5e88a17f4154429a04a89585ccc4d62ad64`.
The isolated Chromium replay selected the stock `ScrollButton`, `Button5`,
`HPAD_NUM_1` and `SPAD_NUM_1` rows and assigned an authored macro. It ran the
middleware import task against fixture storage and exercised the playback
formatter separately. The formatter emitted one repeat for `Once`, the
supplied count for `NTimes`, a release action for `ContinuousHeld`, and
distinct flags for `ContinuousToggle`, `Sequence`, `Queue` and
`PhasedMacro`. `Phased` emitted a separate output type on both edges.
Report SHA-256 `6631b933c1fe51e0ae128affbbd20f08b2b39c7a2b48c97de2af6b47e3739fd7`
in private evidence `synapse-macro-links.cO6XdT/stock`. This measures replayed
software records and formatter output. Playback of the imported button
bindings remains unverified on both Windows and Linux.

The packaged alpha.36 read-only CLI separately observed a wired Naga Pro
with firmware 2.1, sideplate status 4, mode 0/0 and slot 1. Assignments for eleven buttons
matched across the Normal and Hypershift requests.
Capture SHA-256 `dc2aff9d95faded5c7c5073a6d0fd8632d89b7bc82bb65a244e2105067df447f`
in `synapse-macro-links.cO6XdT`. This hardware observation still leaves
independent layer readback and input delivery open.

## Razinux import policy

The linked import requires a supported standard macro in the file for each
direct link. It coalesces identical copies of the same source record and
rejects conflicting copies, missing macros, unsupported nested links and a
button in the wrong sideplate group. Existing bindings for other inputs
remain in the draft. The incoming links get local macro identities before the
workspace transaction resolves name and identity conflicts.

The [authored fixture](../../crates/razinux/tests/fixtures/naga-linked-macro.synapse4)
combines the measured wired performance fields, replay input identities and
the previously captured standard keyboard macro. Workspace tests check that
the CLI bundle saves and exports all four links, that collision resolution
updates their shared macro ID, and that deleting a used macro requires
unassigning it first. SHA-256
`5c333110ff62d5513aaf87caf15ac435fbb4bddc8f3fdd05655852895b5ce36d`.
