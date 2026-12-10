# Naga Pro normal mouse-button assignment

An offline execution of the pinned Naga Pro code traced a wheel-click reassignment to secondary click. The reference task reported completion in three cases, including one where the simulated device rejected the command. A hardware control needs a separate assignment readback and a physical input observation.

## Recovered path

Offsets are UTF-16 code units with half-open ranges. These bundles were acquired for product 143. Their identities in a live assignment session remain unverified.

| Artifact | Build and SHA-256 | REA evidence |
| --- | --- | --- |
| Product UI main | 2610141010 · `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa` | `ev_71f2df67a219ea2450f12f44b775d7279c6bb8f8a90d8423ccd9bd5beabfb14c` |
| Middleware main and chunk 7846 | 2611161215 · main `e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`, chunk `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1` | `ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8` |
| Mouse onboard-memory engine, chunk 7303 | 2611161215 · `eb58dfa5b7c61795c18ba03b938a02c5b80e0e0ada399753d97c84faddcbabca` | `ev_9c49251374d6b1ca74aaaa76f726dfba4b0f904377ca1bd675d487ee408c96d8` |

The UI stores the physical wheel click as `ScrollButton` and the secondary action as `mouseGroup.mouseAssignment = "Menu"`. For the normal top view, the mapping-list action and reducer send `ON_SET_KEYMAPPING` with the list, view index and side-panel layout. The middleware dispatcher selects a feature override when supplied and otherwise calls `taskMakerSetKeyMapping`. Its software profile update and its decision to queue onboard synchronisation are separate. See UI module 61350 [4345114,4345177), reducer [4634111,4634592), and chunk 7846 dispatcher around 1748843 and task maker [594054,598385).

## Measured in an offline renderer

A sandboxed Chromium 158.0.8127.107 executed the recovered UI action and reducer with a fixture containing primary, secondary and wheel buttons. Only the wheel action changed. The UI emitted `SET_MAPPINGLIST`, one mapping broadcast and `MAPPING_UPDATED`. The harness passed that broadcast payload to the pinned default task maker with profile updating enabled. Both values of the onboard-update flag invoked the profile-save and sync callbacks. Only the enabled flag queued onboard work. Storage, scheduler and broadcast endpoints were fixtures. App Engine mapping generation was disabled in these two cases.

The separate slot task `It` in chunk 7846 [1541376,1542334) then ran with fixture slot 1 and the wheel assignment from the UI broadcast. Module 77303 in chunk 7303 [14659,18177) encoded normal mode, physical button 3 and a one-byte button action with value 2. Chunk 7846 [2041939,2043147) and its report builder generated a class 2, command 0x0c SET. The setter updated its cache after the successful acknowledgement. The harness explicitly requested the separate class 2, command 0x8c GET after the slot task returned.

| Simulated SET response | Subsequent simulated GET | Slot task result | Cached wheel assignment |
| --- | --- | --- | --- |
| Success | Secondary click (2) | Completed | Secondary click |
| Success | Original wheel click (3) | Completed | Secondary click |
| Command unsupported | Original wheel click (3) | Completed, with the per-slot error logged | Original wheel click |

The fixture supplied the slot, input map, replies and mutex bridge. The pinned encoder, report builder, response parser and slot task executed. These observations establish how those functions handle the supplied inputs. The editor gesture itself, loaded reference build, real driver, device storage and emitted input remain unobserved. Private experiment `naga-button-assignment-research-current/offline-middle-button`, result SHA-256 `07183ef347df812e736d176f59efd7e97ec2505590441f2572f2c92b58b4f9b5`.

## Physical acceptance still needed

The earlier Windows session opened the assignment editor and closed it without saving. A future authorised test needs the live build, transport, firmware, sideplate and selected profile-to-slot mapping, followed by a baseline read of the chosen button. Capture the reference edit, status, separate GET and resulting physical input, then confirm the original assignment and input after restoration. Wired, receiver, other layers and other sideplates require their own scope. [Reference screen observations](reference-screen-map.md)
