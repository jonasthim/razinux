# Saved brightness and BlackWidow quick effects

The [saved key and Game mode investigation](remaining-digital-keyboards-ii.md) records the current original manifests, middleware and renderer entry scripts. The original lighting constructor, callbacks and writers were recovered from those same pinned artifacts. REA 6.7.0 recorded the six brightness paths in `ev_bba12ff405e24036faa88782e99ecf4975420b17c03497a795882530bc5db430` and the BlackWidow (577) quick-effect path in `ev_ba9a84283f6173340e4b7dcb3b75be30a00f0c428c8f7fd4a6d9f0bbc7a5cc9d`.

| Product | Renderer SHA-256 | Brightness constructor | Middleware SHA-256 | Brightness writer |
| --- | --- | --- | --- | --- |
| 567 | `f005152c6024b1c8fe4aea432527a7f24956e0189471efcd3a438028e8326cf6` | `[5762783, 5763758]` | `69fba1fd9a98902310ed700f36214ef4ecc5cdb4f327327bfe06c629f602d14f` | `Zu` · `[1588656, 1592575]` |
| 575 | `c1b4fb3a4ae7934096b25dd49aebb6268166370781e4ad382d83d7c54a35816a` | `[5591400, 5592375]` | `6993e3b151e99cd21c1a9ecc04a7c8cbcafa723163b0db00048cee2d7ea66280` | `Zu` · `[1592097, 1596016]` |
| 577 | `123eeaa7448cd2d312528910a3a73e883bcfc4392599541f0991ee9b2422234f` | `[5801520, 5802495]` | `b579145abcec82820ce3b598d4051659822d7f41e32c86a3e6200134a9620983` | `NA` · `[1562172, 1566053]` |
| 591 | `9c2ddec9a4c57c83e7b78806d0f9769ec565b5aac4d1f3005893702e8940c557` | `[4926086, 4927061]` | `b58b33f11507f03c2234b67801c70e793f95efb7b724966a473398d3da5d45d6` | `NA` · `[1562170, 1566051]` |
| 592 | `1a14252165453c2ed41fe979b70f9b1285e5b53c871507cb4eef7c59064f7a9c` | `[5179317, 5180292]` | `f212f260aa750103dc3773245df3743b96d5450c68caa7d975a18dc96032b92a` | `NA` · `[1562913, 1566794]` |
| 593 | `590f2e9ed1e1bf289dc19c3414538a0eb59322bc04d35bea32ba414d913bb498` | `[5670747, 5671722]` | `878557bc8428b21bddf7a3f896be4a9c9b2a6dd9115ff75923e80d08b320d339` | `Zu` · `[1588664, 1592583]` |

Product 577's original effect selector occupies `[5893763, 5893954]` in the pinned renderer. The original middleware writer `Ou` occupies `[1621672, 1624538]` in artifact `b579145abcec82820ce3b598d4051659822d7f41e32c86a3e6200134a9620983`.

The original brightness callbacks ran twice, producing integer slider and switch events for 25%, 0% and 100%. The original middleware writer reproduced enabled and disabled states independently of the stored level. The original export handler generated checksum-verified disabled-100% profiles for all six models.

The current renderer configuration factories supplied these original quick-effect choices. Their effect controls require model-specific evidence.

| Product | Original selector choices |
| --- | --- |
| 567 | Breathing, Static |
| 575 | Audio Meter, Breathing, Spectrum Cycling, Static, Tidal |
| 577 | Ambient, Audio Meter, Breathing, Fire, Reactive, Ripple, Spectrum Cycling, Starlight, Static, Tidal, Wave, Wheel |
| 591 | Ambient, Audio Meter, Breathing, Fire, Reactive, Ripple, Spectrum Cycling, Starlight, Static, Wave, Wheel |
| 592 | Breathing, Static |
| 593 | Breathing, Static, Tidal |

The original BlackWidow (577) renderer controls and reducers emitted forty effect selections and parameter updates, including Ambient screen areas, Audio Meter gain, Breathing colours and random mode, Fire, Reactive durations, Ripple, Spectrum, Starlight colours and durations, Static colour, Tidal directions, Wave Left/Right and Wheel rotation. The original middleware writer and exporter reproduced each event and emitted a checksum-verified file. Both runs were identical. The tested storage and bridge callbacks were isolated from hardware.

Razinux admits saved brightness for all six profiles and twelve quick effects for product 577. The other five models retain the measured brightness control while their quick-effect editors remain pending. Physical application, per-key layers and real audio or screen sampling remain pending.

## Retained evidence

| Artifact | SHA-256 |
| --- | --- |
| `second-tranche/legacy-brightness-runtime.json` | `cc9e64b51d4e36048e4a8e3734766e1671e08a3ff9f5506520c9ee059b9dcfea` |
| `second-tranche/keyboard-brightness-exports.json` | `5c72817bc5239229dd15a798edf03c2e928a85233ca1d0c9c37428399295d944` |
| `second-tranche/ui-lighting-config-runtime.json` | `de689dbba77f9dafe24306c2bd88cdc3f01e96c583320390deb112c76c37028e` |
| `second-tranche/legacy-quick-effect-controls-runtime.json` | `0e4e9a27bae4c5f1b00694b6fac13029792550e8493e9377ffba03cbf75a59c1` |
| `second-tranche/keyboard-quick-effect-exports.json` | `7ff1ae89015c5ef3faa6dcebc663c9f84c49a07ea5a5ea8ced6792efe4c86aad` |
| `second-tranche/rea-brightness.json` | `eacc9697cec410aeceaf441511ea2250b8096ee74bf65349bb9a6a9a156257f6` |
| `second-tranche/rea-effects-577.json` | `9de66fc4909df22f512555baec552891c99bd04a0d440b63497229479734a728` |
| Isolated Linux desktop receipt, product 567 | `439407b60cf1fffd24c854f2a4c6932c44180c48a439d6bf2d5dba62893c6a55` |
| Isolated Linux desktop receipt, product 575 | `42dc614dbbc4d104e477372ae1738296655dc558ad7a64d9384423de33b0bdd9` |
| Isolated Linux desktop receipt, product 577 | `6c96c3347b3f8034d6e2509f8d7ee61b6dfffeebf22a615c730309a951590714` |
| Isolated Linux desktop receipt, product 591 | `a1d6aabb05138efa22c170771236ccdb8cc7926e6fba51c93f9287e412aa9552` |
| Isolated Linux desktop receipt, product 592 | `b5c1c0aaa2a0ebe22d06c5900356717bcd872e7283dc6ebebff5b31838186f9c` |
| Isolated Linux desktop receipt, product 593 | `24a1d2f3b7439c7a565ba21e24684045d5a706be22eef48cdf025cf9a305e12a` |

All six isolated Linux desktop trials verified import, explicit brightness save at 25%, preservation of other settings and resident restart. Product 577 additionally verified Wave Left, Wheel anticlockwise and Screen Bottom. Device access was disabled.
