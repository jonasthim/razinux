# Wired Naga Pro lighting effect queries

The wired Naga Pro reported the same six effect IDs for its scroll wheel,
logo and backlight. Effect queries with profile selectors 0 and 1 returned
identical payloads with profile byte 0. The profile byte needs to travel
alongside the requested selector in any Razinux diagnostic.

## Recovered reference code

REA 6.7.0 analysed product 143 middleware version 1.0.0, build 2611161215,
using chunk `7846.f61ac09d901526264e32.js`, SHA-256
`e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Evidence ID `ev_cd93de6c013ef5f8d8dcdd2e818a7aa0c8c16b10b599b6b349cdfdb35a728010`.
This is the pinned middleware from the [Naga acquisition](naga-pro-reference.md).

| Code | UTF-16 range | Recovered behaviour |
| --- | --- | --- |
| `getChromaEffectIDList` and module 65430 `Dd` | [2070746,2070844), [1155090,1155729) | Sends a region selector. The first reply byte gives the region followed by the effect IDs. |
| `getChromaEffect` and module 65430 `a6` | [2071224,2071352), [1157969,1158517) | Sends profile and region selectors. Preserves the returned profile, region, effect, flags, rate, colour count and remaining bytes. |
| Module 87771 | [1887679,1889490) | Declares `[80, 0x0f, 0x81]` for the effect list and `[80, 0x0f, 0x82]` for the effect query. |

REA and Ghidra 12.1.4 also decompiled `SetWriteFFICallback` at
`0x180002570` in the archived Windows `lighting_driver_v1.9.14.0.dll`,
SHA-256 `9b701a56c5ed0c1c30d26452fb5752ee328304a197f9a36cd3c51e0cd6a4de6b`.
Evidence ID `ev_ca362bb4739553174355495d326c135d152277ecc5e8212c44dfafef30876db8`.
The export registers a supplied callback when the driver object has no writer.
The relationship between this callback and the wired Naga effect queries remains
unverified. The middleware and Linux observations below are the query evidence.

## Measured Linux replies

The ordinary-user Linux collector took the existing device lock and verified
the wired `1532:008f` control interface 0, firmware 2.1, mode and parameter
0/0, active slot 1 and sideplate status 4. The same generation and context
remained present after the completed captures. The USB requests were getters.

| Zone | Reported IDs | Effect returned for both selectors |
| --- | --- | --- |
| Scroll wheel (1) | 0, 1, 2, 3, 5, 8 | Off (0) |
| Logo (4) | 0, 1, 2, 3, 5, 8 | Off (0) |
| Backlight (5) | 0, 1, 2, 3, 5, 8 | Spectrum (3) |

Each effect reply contained 12 bytes. The profile byte was 0, the region
matched, and flags, rate, colour count and all six trailing bytes were zero.
An initial capture stopped on the selector discrepancy. A second capture
preserved the returned byte and completed the sweep. A third captured the
same payload for selector 0 and selector 1, with onboard slot 1 active
throughout. The byte's relationship to persisted and live effects remains
unresolved. The measurements do not identify emitted light or supported
write behaviour.

The pinned renderer replay matched all six complete outgoing feature
reports for the profile-1 sweep before returning the measured replies.
Chromium 158.0.8127.107 executed the vendor getters and decoded IDs
0, 1, 2, 3, 5 and 8 as Off, Static, Breathing, Spectrum, Reactive and
CustomFrame. It preserved profile 0 when profile 1 was requested.
The installed Synapse route, effect application and observable output
still need runtime measurement.

## Razinux diagnostic

Commit `fbeb0b6` adds `razinux naga-effects-status [--device PATH]` for the
measured wired device context. The CLI queries each reported zone through
the isolated device worker, checks the region list and operating context
before and after the batch, and prints both profile selectors separately.
It preserves the returned effect ID and remaining reply bytes. The fixed
frame size and region correlation checks are Razinux validation policy.

The source-built CLI ran as the ordinary user and matched all nine effect
list and effect observations in the independent Linux selector sweep. The
Linux device generation stayed the same across the CLI read. Tests replay
the measured reports in memory and cover malformed lengths and mismatched
regions and request selectors. The CLI adds no write command or GUI
capability.

The [Quick Effects trace](naga-quick-effects.md) follows the software
profile through the separate Lighting Engine and its native API boundary.

Private evidence in `naga-wired-effects-reference-current` includes the
following receipts.

| Capture | SHA-256 |
| --- | --- |
| Initial strict profile echo capture | `0ce0dce8946aab683dbebcc7f4407c6659451e5abb1777deeae909e2bae5a205` |
| Profile-1 sweep | `877239c1fd670971749d927495829ce6a7024d7c50f0a6aa1023fcc094f8fc43` |
| Selector 0/1 comparison | `36dadeb3cfa8ebc338f3dad0c46f857fe704e5930355f5792b91a17c539f4a68` |
| Pinned renderer replay | `e895669631d1bdd1f516316b05ef8fa915672985c7df1f2ab54cf1fca6322dec` |
| Source-built CLI binary | `7f72b0e70d1969d39cab8f25556c9c29daf791fc3ae14d94033e55e3ca1a4a15` |
| CLI output | `75ce36f8bf6c1a61efd776b694ed9caae3896c77fdb31d696f854c7550eff882` |
