# Wired Naga Pro proximity sensor readback

On the wired Naga Pro `1532:008f` with firmware 2.1, the sensor list reported
one sensor with ID `04`. The state and configuration reads echoed class `00`
and sensor `04`. State was `00` and all eight configuration parameter bytes
were `00`. Linux observed the same USB endpoint and device mode `00 00`
before and after each successful capture. These values describe raw stored
replies. Their meaning as a lift distance or as the current Synapse selection
remains unverified.

| Getter | Class and command | Request payload | Observed reply |
| --- | --- | --- | --- |
| Sensor list | `0b:80` | `00 00` | `01 04` |
| Sensor state | `0b:83` | `00 04 00` | `00 04 00` |
| Sensor configuration | `0b:85` | `00 04 00 00 00 00 00 00 00 00` | `00 04 00 00 00 00 00 00 00 00` |

The calibration-data and sensor-control queries returned device status 3 in
separate attempts and are excluded from the diagnostic. Calibration and
tracking changes require their own measured transactions and restoration checks.

## Recovered behaviour and replay

REA 6.7.0 evidence
`ev_b6671f2257b57d376d4f49cb1036a1fb5098c7af268b7f64a1973bbbe66a19fe`
covers Synapse middleware product 143 build 2611161215. The selector comes from
`main.bee4eb8d6801f212d751.js`, SHA-256
`e83245a2ab46bc3f12461510d872de8523661af09f55e8910438071e8561e04b`, range
[146153,146192). The packet routines are in module 87969 of
`7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
The half-open UTF-16 ranges for `getProximitySensorIDList`,
`getProximitySensorState` and `getProximitySensorConfiguration` are
[2012430,2012930), [2015032,2015417) and [2016721,2017114).

An offline Chromium renderer used these request builders and decoders with the
unchanged Linux replies. The complete requests matched the physical captures.
Synapse decoded ID 4 as the Avago proximity sensor. The configuration
response contained eight parameters. A ninth parameter was absent.

Private evidence is in `naga-wired-sensor-reference-current`.

| Evidence | SHA-256 |
| --- | --- |
| Linux sensor list | `c27c962fe569744c02d1c8eff2fe8b70ba2f38f955155119716395851330f772` |
| Linux state | `abf1ffd44bea6a82a871f127e6cdbc28bde72bb649060d8c77f0ea362c073e3f` |
| Linux configuration | `1cccbd17cec578a73eab98370a01d9b46694c390b1bd83ed91b9100a3cf0ed7f` |
| Renderer list replay | `031c0ba825c61274e6abc616ed4d0310f51f02fe665d32157544e54f4288db27` |
| Renderer state replay | `e27e08a9c472cb520d276810f583e7f96b323bb74dfce57a2328563c07d85d63` |
| Renderer configuration replay | `056ff61bc6eabf7b859aff1846955aabef3d29f00c8bcddf4c67d652ce05ba08` |
| Rust diagnostic on the same wired device | `0a6200435271edc63da75169c82b89e60bd8f8d23caf0f8a0a754ffcc336aee9` |

## Linux diagnostic

`razinux naga-sensor-status [--device PATH]` checks the wired product and the
reported firmware, mode and sensor list before querying state and configuration.
It checks the echoed selectors and final device mode before reporting the raw
values. Receiver behaviour and other firmware versions remain unverified.

## Desktop sensor readback

On the measured wired connection, **Performance → Lift-off distance → Read
sensor** displays the reported sensor ID, raw state and configuration bytes.
The resident uses the diagnostic's existing six getter requests through its
isolated device worker. The observation clears on disconnect or navigation.
The lift-off editor remains unmapped pending measurement of the tracking
setting and its restoration.

The published alpha.29 diagnostic repeated the physical observation above.
The output SHA-256 is
`19d655f03d281d4525891610f6a75657863631296977fe8132f0f44c20dbc3b7`.
The desktop integration fixture uses the same observation to verify one
request per click, independent power readback and result removal on
disconnect. A native 1280 × 800 X11 run displayed all eight parameter bytes
with the host HID interfaces masked. The private desktop receipt SHA-256 is
`57809757ed435358a195dab86c99e8df0c192fad80580241ea36e961903b2ed9`.

The published alpha.31 desktop and resident repeated the physical read
on the same wired product and firmware. A private 1280 × 800 X11
session exposed only the cable-connected control endpoint. The packaged
CLI matched the desktop values, and the USB connection generation stayed
the same. The desktop receipt SHA-256 is
`24d910f315ada1a8aabe0492562c5274fd364693a9027f25854c45375dd1241c`.
[Published package verification](../releases.md#published-wired-naga-pro-proximity-sensor--010-alpha31)

A separate Linux guest replay sent the captured report bytes through
`hidraw`, the isolated worker and a resident session client with no host USB
attached. The normal case completed six report pairs. An injected mode
change discarded the result at the final check. A wrong sensor selector
stopped after four exchanges, and a receiver request sent none.

| Linux guest serial log | SHA-256 |
| --- | --- |
| Normal | `bc350971e5077909476ca8066bd3c545a40c7538ed3284cea512d81fe39aeeff` |
| Mode changed | `50313a197667f02d25a10354cf8154b0fc3b6271f6ab6b95830df44a632ed431` |
| Bad selector | `d71ae82e5586aaffb6fd34efdccea2941e9a5e6a135382aaa3e4ae6d5246e8d7` |
| Receiver rejected | `51ad86d302eb988e2936accb5888dcd60b6f79999b43a3e131b6b50c0e1d788c` |

## Linux USB replay

A disposable Linux guest ran the Rust command as UID 1000 against a dummy-HCD
USB device with the measured report descriptor. The normal case reproduced
six getter exchanges from the wired captures, including the final mode check.
A synthetic state response with selector 5 stopped after four exchanges and
printed no sensor observation. The receiver case rejected the product before
sending any report. These cases used no physical USB passthrough.
The replay receipt has SHA-256
`0d6c0485a46c717b2d8e9d6ad1e25059c16b01f5e71078d0b7e19ef753184851`.

## Smart Tracking middleware replay

The pinned product 143 middleware build 2611161215 selects
`smartPixartCalibrationEngine` in main [261390,262050). In chunk 7846,
module 19373 selects that engine at [252718,252850), converts the tracking
inputs in `Qe` [256645,257678), and uses the mode and height tables
[249528,249574). The selected engine is
`smartPixartEngineManager.0c5e67ea36c84e424226.js`, SHA-256
`f200c62929e74e50ae237be6d4b98bf612629dd01709a9ba7776b57d3e8bcabb`.
Its Smart Tracking Apply state [3048,4263) sends the sensor-state request
before the lift-setting request. REA 6.7.0 evidence for the engine is
`ev_cef3e10c7fda42239a4f68c267432477c8614edeef245dd082579e62ea401749`.

The replay passed six profile inputs through the pinned conversion, Apply
state and module 87969 request builders. It intercepted the transmission
boundary and supplied synthetic replies. Every successful case issued
`0b:03` with class `00`, sensor `04` and state `00`, then `0b:0b`
with class `00`, sensor `04`, and the selected mode and height bytes.
The request builders are [2015417,2015837) and [2023070,2023714).

| Input to the middleware | Lift mode | Height codes |
| --- | --- | --- |
| Symmetric tracking distance 1, 2, or 3 | `01` | `00`, `01`, or `02` |
| Asymmetric landing and lift-off indices (1, 2), (1, 3), or (2, 3) | `02` | `00`, `01`, or `02` |

A failed sensor-state reply skipped the lift request. A failed lift reply
produced a failure notification after both sends, with no restore request
in this Apply state. The replay receipt in `naga-smart-tracking-current`
has SHA-256
`4a35fcd78c93e7633205e76a7dad95acaf398f2e3b6735f241f481c3faf4d3b7`.
Live asset loading, physical tracking distances, the active lift-setting
readback and safe restore remain unverified. The earlier configuration
getter's zero bytes still carry no verified Smart Tracking selection.

## Lift read and profile state boundary

A follow-up REA 6.7.0 pass used the same pinned middleware chunk and recorded
`ev_a0c5d8990df1794c9ee7633dc70dd965e93a1196958aa70a381ee533a213d938`.
The original `getProximitySensorLiftedIndicator` at [2022245,2022640) sends
`0b:8a` with class and sensor selectors. Its decoder [1962686,1962849)
decodes the third byte as `lifted` only after a successful reply. An
earlier descriptor expression [1958915,1959156) evaluates a candidate
`0b:8b` descriptor and discards it. The path that actually uses the
bound descriptor sends `0b:0b` to set the lift mode and height.

A guarded read on the cabled firmware 2.1 Naga sent the recovered
`0b:8a` getter for class 0 and sensor 4. It returned status 3 with reply
bytes `00 04 00`. The control endpoint's USB generation and mode 0/0
matched before and after the batch. The pinned getter and decoder replayed
the same reply and produced no decoded indicator. No setting or mode
was changed.

The profile task at [592299,593964) separately persists a selected
calibration profile and the supplied lift-off range. It preserves the
stored `smartTracking`, `presetTracking` and calibration mode fields. An
offline run with software storage confirmed that the save can complete
without queuing application, and that the save can precede the queued
calibration task when both are requested. The accessor [256347,256643)
reads `presetTracking` from local storage. Neither path establishes the
firmware's current mode or height. The recovered setter still needs an
independent measurement of the effective setting and restoration before
Razinux can expose a physical Smart Tracking editor.

| Evidence | SHA-256 |
| --- | --- |
| Getter-only Linux capture | `718be58f6d9da70c6b361923e9322ddf1e9452037c0b0394c5b82d0bd647b0b1` |
| Pinned getter and profile storage replay | `fd4504c07b93802bbe8b8824c4abd82fac872362be0265c5b20a842fff27087d` |

## Saved lift-off choices

The pinned product 143 middleware build 2611161215, chunk 7846,
SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`,
stores the Smart Tracking payload through `it` [258553,259150).
The export task `nn` [621503,623175) reads the profile list separately
from the device-local calibration settings. REA 6.7.0 recorded the projected
ranges as
`ev_c5d4770d4d5719fbf0a5eef5d356d329c8cc568ff631cf3b5ae6973779837dbd`.
An isolated Chromium replay of
these source ranges stored all six choices in the device-local calibration
record and reread four exports through the pinned Profiles reader. Those
exports carried no device-local calibration value. The replay's receipt
has SHA-256 `8474ba0df7d99443915812cb3f663ab324f96102ecdd7e3f73f974302bb5965d`.

Razinux's saved Performance page lets a Naga Pro profile hold one of three
lift-off choices with symmetric or asymmetric cut-off. The choices use the
order of the middleware cases above. This is a Razinux workspace preference
that starts unset. Saving it does not issue a device command. The connected
Performance page retains the raw sensor reads while effective tracking
and restoration still require physical validation.
