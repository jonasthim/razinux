# Mouse mat Tidal renderer

The original Lighting Engine build 2610290805 main JavaScript SHA-256
`e9fa1f45b7507c6c0de9db72253e80d17f97c92f909a1b557ad6c47249965522`
and its four multicolumn Tidal-capable mouse mat manifests were reused.
The original UI export replay supplies the fixed colours, direction choices
and random mode. The combination of random colours with direction zero
was additionally executed through the original host effect creation path
using the previously observed settings fields. The original host supplies
native effect 19 at angle 160°, width 100%, speed 10, with the original
logical matrix centre. These are isolated reference executions.

The native `RzLightingEngineApi_v4.0.55.0.dll` SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`
uses the palette, angular projection, phase update and seeded random
colour routines recovered in the [Naga Tidal investigation](naga-tidal-lighting.md).
REA 6.7.0 and Ghidra 12.1.4 also recovered the geometry setup function
`0x180067830` (evidence
`ev_e19517328f32c515b8d9079273b1081fb8a17ab855662e9872027371ba818196`).
The scoped Ghidra readiness checks succeeded. The function converts the
supplied reference centre from 40-unit coordinates using the manifest's
LED dimensions, then calculates the furthest logical extents. The existing
initialiser at `0x1800675c0` truncates the signed angular extents before
summing their absolute values. Single-precision speed and length calculation
then produces 124 or 125 effect ticks for the current layouts.

| Model | Logical matrix | LED width × height | Effective centre (row, column) | Cycle ticks |
| --- | --- | --- | --- | --- |
| Firefly Hard Edition | 9 × 7 | 100 × 60 | 2, 1 | 125 |
| Firefly V2 | 9 × 7 | 100 × 60 | 2, 1 | 125 |
| Strider Chroma | 5 × 9 | 210 × 170 | 0, 0 | 124 |
| Firefly V2 Pro | 1 × 15 | 40 × 40 | 0, 7 | 125 |

The earlier 40 ms sampled reference output matched the recovered calculation
at all 720 observed frames once the geometry and cycle were accounted for.
The faster probe then sampled each native output row at 4 ms and aligned
colour changes to the monotonic 40 ms tick interval. The test data contains
501 ticks per model/effect case for both fixed-colour directions and both
random-colour directions. Two initial Firefly V2 captures matched the
calculated row sequence at a one-tick offset relative to engine enable;
independent repeat captures matched the unshifted alignment. All receipts
are retained. The final fixture contains 8,016 exact matching aligned rows,
including multiple wave cycles and recycling. Single-pixel mats do not have
a reference Tidal selection and the Rust constructor does not admit them.

The wired Naga preview now shares the same spatial wave state. Its existing
all-feature lighting tests continue to compare the original frame sequences.
Neither the native DLL probe nor these unit tests use physical USB.

- Geometry REA receipt SHA-256 `54abd05173b062ba4161e70624e3056230ac9316358afeb075d0652a24dfa44b`.
- Custom host dispatch SHA-256 `6ff0e56984892ee9e069ad7e0beabc35e27323ff3e624447e6759012be311c17`; random inward dispatch SHA-256 `351ceb4da817f70b59be5673964a2c6625fc385bb8adc6542fe78e1cd16f054b`.
- Native alignment receipts SHA-256 `785cbc1ca70bcbdf75d1bcd1c90c1fa691a207994cde32256d30a7788d8c66a2`, `fece7bf08d4ab90edb6c3ce59e150ec0172ff3780081790457a63f4e8459fdf5`, `8f3e7fc977e219585501f62be7a3dd276141765294133f688acad571b70cbca8`, `5f1d9b9070562f2344f741a63e55acf536dcaa9f2597546304c8a29d51b8bfd0`.
- Rust fixture SHA-256 `05188f1d69118076adebeca7082074ccf496aa2ca2d98120b9766f2a02fae586`.
