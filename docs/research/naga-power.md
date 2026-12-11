# Naga Pro power settings readback

The wired Naga Pro on USB `1532:008f` and firmware 2.1 reported a 60-second
on-battery idle timeout and a 5% critical battery threshold. The Linux HID
endpoint generation and mode `00 00` matched before and after the successful
read batch.

| Getter | Class and command | Request payload | Observed reply |
| --- | --- | --- | --- |
| On-battery idle timeout | `07:83` | `00 00` | `00 3c` |
| Critical battery threshold | `07:81` | `00` | `0d` |

A separate batch stopped when the auto-sleep mode getter `07:88`, selector 0,
returned status 5. The timeout readout establishes only the returned value.
The enabled state and actual transition timing stay unverified.

## Recovered behaviour and replay

REA 6.7.0 evidence
`ev_78e7eeefcb00f6d80e241af72ae8349d046c44b3dd6856df493090dd23020980`
uses the pinned product 143 Synapse middleware build 2611161215, chunk 7846
SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Offsets below are half-open UTF-16 ranges.

| Module | Range and behaviour |
| --- | --- |
| 87969 | `getTimeToSleep` [2008551,2008632) and `getCriticalLevel` [2008207,2008290) call the shared power decoder. |
| 57413 | Timeout decoder [1015199,1015256) reads two bytes as seconds. Threshold decoder [1014208,1014270) floors the first byte as a percentage of 255. |
| 57938 | Timeout header [1023692,1023719) and threshold header [1023436,1023463) declare lengths of two and one. |
| 87887 | Sleep settings read [1900483,1900849) treats the enabled state and timeout as distinct values. |

The offline Chromium renderer ran the original request builders and decoders.
The complete requests matched the physical Linux capture. Its unmodified
replies produced 60 seconds and 5%. The private records in
`naga-wired-power-reference-current` are:

| Evidence | SHA-256 |
| --- | --- |
| Successful physical Linux read | `9de0a0d08e72ea1436e0dc90b68628c25c0b07bb5e63ad30f22835ae5e5940b2` |
| Renderer replay | `9ad6498a427d0dcd81a044892389a7eadd8ad43b17b6e88a95518ca040143739` |
| Earlier auto-sleep mode rejection | `fd627b5d991d4bdd19fa8a4f76304de6e752401326ef2ce37defbae69bc2591b` |

## Linux diagnostic

`razinux naga-power-status [--device PATH]` uses the ordinary-user isolated
worker. The command checks the measured firmware and mode, both reply lengths
and final mode before printing the two observations. The source-built Rust
diagnostic reproduced both values on the same wired mouse. The output has
SHA-256 `d747c9a728cc85db13a077ec74e047965543cba8724fddb8a02a8c50ee5c14bd`.
Automatic transitions and setting edits remain open.

## Resident read

The resident runs the same guarded read in its isolated worker. The request
uses the current wired USB connection and returns the timeout in seconds and
the raw threshold byte together. The guest replay used the physically captured
frames on Linux `dummy_hcd` and `raw_gadget` with an ordinary-user resident.
The normal case reproduced `60` and `13`, the changed-mode case discarded both
values, and the receiver case rejected the request before any feature report.

| Guest serial evidence in `naga-wired-power-resident-current` | SHA-256 |
| --- | --- |
| Wired success | `b2f8becf62570a2a5921e33e56cb424677c99dd5b6cacd40a0032d6e33adddeb` |
| Changed final mode | `7d44018e570ce57b40893b3201ed8636f509b78f81bc7ad28a8234c91ab91c70` |
| Receiver rejected | `6846a44b4cceede1db1f4495b2fff552ca8ef0bddb973ca1c10726aafb5f6445` |


## Active USB receiver read

The Naga Pro receiver (`1532:0090`, interface 0) reported the same timer and
threshold on firmware 2.1, mode `0/0`, with link status `01` on both sides of
the observation. The capture retained the same Linux HID node and USB parent
generation. Chromium replayed the unchanged replies in the pinned Synapse
middleware with receiver ID 144. Its existing REA-analyzed getters decoded
60 seconds and 5%. All packets were read requests.

| Receiver evidence | SHA-256 |
| --- | --- |
| Physical Linux capture | `a4df5d580bf406257002a9684624a2f80bdc616b7c5dd4ef83b49ae0d4253ae6` |
| Pinned middleware replay | `33c66026cdd51ef7f6e28ccdbd40839c37adcd4e65f0da913f4a739417537931` |
| Ordinary-user Rust command | `7f7f8e221131ad8d3c140fe012ded290323b8d0dee3f407e2aae79aea093b7c5` |
| Native desktop on Linux USB replay | `6dbe1130c3f3be80bfa4d62535e5ce00b35133919eebd7e5094ca03e2a76ea43` |

## Desktop read

Use **Gear → Configure → Performance → Read power settings** with the Naga Pro
connected by cable or an active receiver. The sleep timeout applies on battery
power. The receiver desktop replay showed the stored 60-second timeout and 5%
warning after the click. The wired desktop regression verified the same
display, an explicit read and removal of the readout after disconnect. The
worker checks the operating mode for both routes and brackets receiver reads
with active link checks. The timeout's enabled state, actual sleep transition
and physical setting edits remain open.

A source-built 1280 × 800 X11 desktop independently read the stored
60-second on-battery timeout and 5% warning from the cabled firmware 2.1
mouse. Both values appeared after the explicit read. The receipt stored
with the private desktop snapshots has SHA-256
`52bae4bc876e77ae06e592f8a5605c40ca3e9a81f8ea062f64b522264381f96a`.
