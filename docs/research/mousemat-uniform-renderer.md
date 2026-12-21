# Mouse mat uniform renderer

The original `RzLightingEngineApi_v4.0.55.0.dll` (SHA-256
`cd9fc2a61ff920b9b73e1f5e27632020e2f8586f443e426a875ad3b042b714fa`)
and the seven pinned Lighting Engine manifests were exercised with no
physical device or network access. The earlier REA and native output
investigation recovered action 33 at `0x180021ac0` and documented the
[original host effect and packet routes](mousemat-native-lighting-frames.md).
The uniform colours and startup composition use the same DLL code recovered
by REA 6.7.0 in the [Basic engine startup investigation](naga-lighting-startup.md#recovered-reference),
including the single-precision opacity and palette accumulation. The
[original spectrum palette](naga-spectrum-lighting.md),
[breathing palette](naga-breathing-lighting.md) and
[random sequence](naga-random-breathing.md) are shared with the wired Naga path.

The native effect creation requests for the custom colours were reproduced
from the original UI's retained exported profiles in the current pinned
Lighting Engine JavaScript. The four settings per product comprise Static
`#2468ac`, single-colour Breathing, dual-colour Breathing with `#ac6824`,
and random Breathing. The original host converted colour order and selected
the native mode and duration. All seven original profiles gave the same
uniform effect parameters. The original renderer's output was subsequently
captured for the four custom settings on four representative layouts. Random
captures record the UTC creation-time interval used by the original
seed computation.

The native probe polls the original DLL every 4 ms and records each event's
monotonic performance-counter timestamp relative to engine enable. It was
built from the previously used startup probe, with the maximum sample count
expanded to allow a complete 37.74-second Spectrum cycle. Source SHA-256
`a7f6d916845e138239913662c94e7d36979293cc67391f447219f0a8484bf1bb`;
probe executable SHA-256
`5261ac37d5e35410ce1980bcb9f883d2669b899197f3898952500038c7ff2673`.
The poll returns the current frame at each observation. Repeated identical
colours were collapsed by their timestamp and aligned to the 40 ms render
interval, before comparison with the independently recovered Basic palette
and startup formulas. All columns of every native event were equal in these
uniform cases. The observed default dataset covered 21 cases across seven
products. Static covers the 75-tick startup, single-colour Breathing covers
176 ticks, and Spectrum covers 944 ticks on the Firefly Hard Edition and
Strider, with 180 ticks on each of the other five products.

The custom dataset covers 16 model/effect cases across Firefly Hard Edition,
Goliathus Chroma, Firefly V2 and Firefly V2 Pro. It checks the full initial
Static transition, one single-colour or dual-colour Breathing cycle and two
seeded random cycles. Two initial custom runs had gaps in polling and RGB
mismatches against the formula. Fresh captures of those cases matched all
aligned ticks. The failed receipts are retained separately, and the fixture
uses the successful repeats.

The Rust protocol tests compare the complete device-ordered row on every
one of the 4,545 default and 3,812 custom aligned ticks. The existing Naga
preview codec shares the palette and opacity helpers. This establishes the
uniform rendering contract at the recovered engine tick cadence in the
isolated reference runtime. Physical USB device timing, firmware behaviour,
spatial Wave and Tidal rendering, and audio meter rendering still require
independent validation.

- Custom original host dispatch receipt SHA-256 `298c4bbf42120a7af2c99fbb33c65d28159473ffba546f208b332208ec27a766`.
- Default native capture batch SHA-256 `e49aa1d037bf6e2ca88e2046a2112d8ff9eb9f62bda6643dc1cbd796289e3ca6`; aligned comparison SHA-256 `cf009261c9614c7f202d8e7d11ab63010c5e89727c19040e8e256bc136861a49`.
- Custom initial native capture batch SHA-256 `01695068df29a711e3ab4cc0fde45729fddc7f9ca8cd73ced55ca0fc2de9f200`; aligned comparison SHA-256 `4c9c84617d2766e2c4892fc163dec4458c378b127bfbd4b005ccd463aca534c5`.
- Custom repeat capture batch SHA-256 `751b7e83070da20855c62c1998c4dfa3807f558114ab3b0656f8b2765b533dc0`; aligned comparison SHA-256 `b9eeb2fddab3cec0bf65aab94c6e829a9e4ed9544047a0f22e220569aa359db5`.
- Rust default fixture SHA-256 `9dc9050b7f51cd67589f7dbae61efbbdc931b56fa4b62f0d514da9ff39e62108` and custom fixture SHA-256 `2b2c90d339fcc20c9779119ba1466cf1645fce8215e1d88f5ec9683210417f80`.
