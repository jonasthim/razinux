# Naga Pro inter-device assignments

The reference editor can assign one mouse button to a function on a second
device. The saved assignment identifies the target with a Synapse product ID
and display name. The Linux backend still needs independently verified
per-device routing and physical input acceptance.

## Pinned reference code

REA 6.7.0 recorded the renderer, shared option tables and middleware
under `ev_7a2b36ecac92bca086fad9fa13f1dd2086495f6dac31b768563e82c7d118a174`.
Ranges are UTF-16 offsets with an exclusive end.

| Artifact and build | SHA-256 | Recovered ranges |
| --- | --- | --- |
| Naga Pro renderer `2610141010`, `main.060d6222.js` | `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa` | Mapping row `[4307300,4307380)`, choice tables and identifier conversions `[4316416,4318114)` |
| Naga Pro renderer `MapInterDevice.c1d81618.chunk.js` | `681f7ac03b4eaa6dbefd7cba3f29b88e4c049df4547ff89147278f0d44d2afce` | Parent `[551,9095)`, sensitivity `[9102,15766)`, keymap `[15773,17160)`, profile `[17167,21938)` |
| Naga Pro middleware `2611161215`, `7846.f61ac09d901526264e32.js` | `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1` | Press and release conversion `[292618,293702)`, receive `[1319566,1319979)`, send `[1320003,1321226)`, profile export `[621503,623175)` |
| Profiles reader `2610141116`, `6360.49064bb7.chunk.js` | `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` | Reader instance `[180785,181823)` |

## Editor and file observations

An offline Chromium replay ran the pinned parent and all three subeditors
with authored device lists. The editor excluded the source product, products
marked single-profile, explicitly disabled targets, gamepads and linked
receiver entries. Mouse targets offered profile navigation and sensitivity.
The keypad offered profile and keymap navigation. The keyboard offered
profile navigation.

The replay generated 15 actions. Profile navigation offered next, previous,
cycle up, cycle down and a specific profile. Keymap navigation offered next,
previous, cycle up and cycle down. Sensitivity offered hold, stage up, stage
down, on-the-fly, cycle up and cycle down on the Base layer. The Second layer
omitted on-the-fly. The source automation flag independently omitted hold
and on-the-fly on both layers in a separate fixture.

The nested `interDeviceGroup` retained the selected action, product ID and
display name. The specific-profile case retained the destination profile GUID
and requested lighting effect. The hold-sensitivity case retained separate
1250 and 2350 DPI axes. A catalogued disconnected target retained a
disconnected state. A target missing from the fixture catalogue acquired an
unknown-device state.

The pinned exporter and Profiles reader round-tripped all 15 variants in
separate profile files. One specific-profile export contained both Base and
Second-layer bindings. The replay used the six-button sideplate. The export
receipt SHA-256 is
`99f2da5855c58bb9950e8928031ad3f0ec6565804c72268183f1277d59e4e518`.

The published alpha.49 CLI prepared profiles from all 15 files. Its draft
preserved zero of the 16 inter-device rows. The comparison receipt SHA-256 is
`1bd281d3000c707b9ddfa2b4affa00d2bdccff2f0c4840b971badb915ac313bb`.

## Target routing

The middleware replay sent a message to the first runtime row with the saved
product ID. Two target devices with the same product ID and name produced
identical saved mappings. Reversing their runtime order changed the receiving
window. A missing target emitted no message. Razinux will require an
independently verified device identity to route an assignment unambiguously.

The replay produced destination output on press. Release carried a second
output for hold and on-the-fly sensitivity. The on-the-fly path also replayed
the target-ready notification and queued release. The receiving middleware
routed a specific profile with a lighting effect to both handlers and passed
the sensitivity operation to its inter-device handler. The capture used
fixture runtime storage and intercepted messages.

The replay receipt SHA-256 is
`94ae116d0d602eaed6069c39c459d511303f6275ebeb73f513e152ca2e4a1f07`.
The private manifest SHA-256 is
`08696f905472770363e0ae046d3927f908bbf522a5478183ac38cadb1a4bf571`.
The installed Synapse route, physical source input, destination settings and
disconnect or reconnect behaviour still require a paired-device trace.

## Editing an imported action in Razinux

The same pinned renderer and file writer replayed all 15 variants again.
REA 6.7.0 recorded the renderer and middleware projections in
`ev_eedbc7ae54c9972300071acbaa0a18acbe408ecfbf44d29e1ceb0fb7ad6ebeca`.
A follow-up Chromium replay reopened the specific-profile, next-keymap
and hold-sensitivity assignments. Changing them to previous profile,
cycle keymaps backwards and sensitivity down preserved their target
product IDs and names. The sensitivity change kept independent 1250
and 2350 DPI values. The previous-profile action removed the specific
profile GUID and lighting effect. The transition receipt SHA-256 is
`75b00cde8da1afdf483c001a8b68053638122c0797670d9758c6e457f5ac8e8a`.

In **Profiles → Edit saved settings → Buttons**, select **Edit inter-device
action…** from an imported assignment. The editor offers alternatives
in the saved action's category for the same target. Profile and keymap
actions offer next, previous and both cycling directions. For sensitivity,
stage and cycle actions use the existing target. An imported hold or
on-the-fly mode can be kept while editing the row. Its target-specific
settings are preserved. **Done** stages the change for **Save to profile**.

An isolated native desktop and resident opened a profile generated by the
pinned writer at 1280 × 800 with devices off. The test cancelled and
discarded a Second-layer draft, then saved three actions across both
layers and reopened the same workspace after a resident restart. It compared
the complete stored profile, including 25 untouched button assignments and
the sensitivity axes. The imported profile SHA-256 is
`81b5d6ccecfd13d37e888061c820970eabb31b969194f06b9fdef20dc3fbb661`.

Razinux allows this saved edit with the physical target offline. An existing
specific profile reference can be retained. Changing the destination,
choosing a different specific profile, setting new target-specific DPI
values, and sending the action to hardware need separate support.
