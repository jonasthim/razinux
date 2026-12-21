# Saved microphone controls for Barracuda V2 Pro

The current Barracuda V2 Pro product 1427 (middleware build 2611060335) passes `hideMicNoiseCancellation: true` to the microphone enhancement component. Its visible choices are volume normalisation, voice clarity (both 10–100), and sensitivity (1–5). They are mutually exclusive. The separate sidetone component receives a maximum of 15, with minimum 0 and step 1. Its slider sets the enabled state from whether the level exceeds zero. Razinux exposes these four saved controls with their measured bounds and preserves the hidden ambient noise reduction field from the imported profile.

The original component classes, exact page configuration, dispatch authors, THX V4 capture storage methods and independently pinned `micFeatures_fw` sidetone storage action ran twice in independent offline Chromium contexts. The profile export retained the previous hidden noise reduction value. The final state was sidetone 9, sensitivity 5 enabled, volume normalisation 66 and voice clarity 100 disabled. The original component replay supplied an explicit active microphone input to exercise the controls, and did not interact with USB hardware.

REA 6.7.0 recorded the original projections in `ev_f8930545765577c5c42a6e849a8a0a85e366176dc7d18d93ad273a726b37bffe`.

| Artifact | SHA-256 | Function or range |
| --- | --- | --- |
| Lazy renderer 3132.f3d91dde.chunk.js | `fec044ffcbfb71f2afd1fd9101d74687c749931818938bf0d329f79f00307a66` | Enhancement class `[492290, 496230]`, sidetone class `[477166, 479416]` and page props `[498582, 498680]`, `[498955, 499049]` |
| Middleware main | `0c7c7b416895f640ee40e54f786fb813385959f8e708fc5594dcc2de2be3e0a3` | THX V4 capture volume normalisation `[724851, 724979]`, voice clarity `[725536, 725650]`, sensitivity `[726908, 727020]` |
| `4813.3cf7021850c4b6c20dc7.js` | `7486ef66132e79e9f1756149569ad09a00ead74434ecd5cc6c80c159414ddb1b` | Sidetone event `[948, 1640]`, storage writer `[6686, 6860]` and updater `[6861, 6981]` |

The firmware feature configuration for sidetone selects profile storage and supports storing the enable state. The independent physical Linux device route, firmware control and DSP equivalence remain pending. The separate AI noise cancellation, microphone EQ and other audio controls need their own evidence.

| Evidence artifact | SHA-256 |
| --- | --- |
| `mic-features-chunk.json` | `11d5b03cc562f488c5c3f290416a3241754792b201628a0ccb1475a69468a427` |
| `1427/microphone-projection.json` | `2671ab3b67a783ce0019762e3b5f8f8495df121709ba253fb1305a7bfcc9e0a8` |
| `microphone-renderer-runtime.json` | `ffbb0c2d0aae70d19ab33cec00bfbbc583693fcfbf1d08a1dbada83c9d2a610f` |
| `microphone-audio-exports.json` | `db7af999ac6563856fbd8157d08d1b7376d46f79ac7ca51d8453f1b01c61a1c2` |
| `rea-microphone-enhancements.json` | `6c84d976e32df7a370691f20e998a2b05614c47139fa8bfecdc53804e1dc8c6f` |

The isolated native desktop imported an edited Default EQ bank, exercised Discard, saved the measured microphone controls with exclusive enhancement selection and independent sidetone, and confirmed the microphone values and equaliser bank persisted after restart. The desktop acceptance receipt SHA-256 is `af33ac98e0f1ac694d18f4e31a03d8a72d8adb0f7f462398d5b0634fa8ddad91`.
