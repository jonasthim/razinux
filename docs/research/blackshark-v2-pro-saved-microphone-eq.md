# BlackShark V2 Pro saved microphone equaliser

Both retained current reference renderers use Default, Mic boost, Broadcast, Conference and Custom with ten editable bands from −12 to +12 dB in integer steps. Two isolated executions of each original renderer exercised all five modes, changed the first and last bands to the limits, switched to Broadcast, returned to Custom and reset the custom bands. They emitted the original reducer's eleven middleware events. Both original profile writers and the exporter preserved the same custom arrays across the complete sequence. REA 6.7.0 recorded the renderer, caller, reducer and storage projections in `ev_235bdee7e8664195cd56b5e240bbb3ae6e3eb6642ba2d34e20def56677062593`.

The UI module and exact original custom exports use 31, 63, 125, 250, 500, 1000, 2000, 4000, 8000 and 16000 Hz. The separate middleware factories both declare 125, 250, 500, 750, 1000, 2000, 3000, 4000, 5000 and 6000 Hz. Razinux supports the measured renderer and exported saved bands. The 1320 middleware preset arrays also use those declared frequencies. The 1365 middleware preset arrays retain the same 31–16000 Hz frequencies as the renderer. These mismatches require a separate physical DSP and restore investigation. No device writes or audio processing were performed.

| Product | Renderer SHA-256 | Constructor and render, caller, options and reducer ranges |
| --- | --- | --- |
| 1320 | `5df62ba7e071d6cf387515f4abb1c8e2999b9cfc60b643c3cad2e10abf24dade` | `ZH [5370857,5373900)`, `[5377550,5377814)`, `[5377710,5377782)`, `[4727033,4727364)` |
| 1365 | `278ee54484539309374000341d2edc2c9ee3ec4a00adc33925fcb7a174d8de56` | `cM [5187595,5190641)`, `[5212435,5212585)`, `[5211987,5212059)`, `[4726194,4726525)` |

| Product | Middleware SHA-256 | Generic storage and legacy task ranges |
| --- | --- | --- |
| 1320 | `a247cf59d64116fc7d068b4b514b0c27982cd144c3a7929dd9b65f0898d69848` | `[998471,999193)`, `[1515534,1517082)` |
| 1365 | `f29b1e7d752db29dd86b29fa3976fbcb138de9c0005c9787cd6f332f2437f706` | `[1204581,1205303)`, `[1600671,1602219)` |

| Evidence artifact | SHA-256 |
| --- | --- |
| `mic-eq-renderer-runtime.json` | `3c171c07a49d3aa6b8b0a833b440dfbcc2e932f72f1efa1e3695326184ffc35b` |
| `mic-eq-exports.json` | `2582b15539bc0d948fcb8751efeb874e239abb87ff3dd53e98a3fd1f12f5283d` |
| `rea-blackshark-mic-eq.json` | `064568a44132c3d8085bbac85c43a3133179fc2608f2c31b7b8caf185973caf5` |

## Linux desktop acceptance

Both isolated desktops selected Conference, edited a custom band, saved and restarted the resident and GUI while preserving the original playback banks and microphone enhancement settings.

| Product | Desktop receipt SHA-256 |
| --- | --- |
| 1320 | `0ae1a7220a63208ee618c5aaee0b186760e3167ad27334220ee34fe9a6a7c970` |
| 1365 | `283b534bdb7874a2273347705106cc62e01322f34066b8cf9cda1560819e1e50` |
