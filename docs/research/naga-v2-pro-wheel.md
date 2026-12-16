# Naga V2 Pro saved wheel settings

In **Profiles → Import**, choose a Synapse 4 MOUSE file for product 167.
The preview shows the selected wheel mode and whether the active custom
mode uses linked directions. Import preserves the wheel preferences, DPI
stages, wired and wireless polling rates, and brightness in an unassigned
profile. `razinux prepare-synapse4-naga-v2-pro SOURCE PROFILE_NUMBER`
prepares the same profile at the command line.

The importer reports skipped button rows, including rows for each sideplate.
It retains browsing application names and paths as saved data. Quick effects,
sleep lighting, low-power behaviour, live wheel editing, and applying saved
wheel or browsing preferences need separate support.

## Reference evidence

| Original artifact | Version or function scope | SHA-256 |
| --- | --- | --- |
| Product 167 middleware manifest | 1.0.0, build 2611130638 | `a351e2da1d014e89a3d45242a656c277974d0bd603ba529b925d64bf77fc4f12` |
| Middleware `main.1aa0156ace0044792ebd.js` | Factory 20783 `[235827,256707)` | `860536234caba8bf840d3f7fc7dbfc828a809866c791aeef79a885d2cb6c9920` |
| Middleware `763.5faeb72e96d4b11b6951.js` | Wheel saver `go` `[1673059,1676258)`, profile writer `nn` `[1608572,1610253)` | `eac70267215e9123b3beab219a1c468e988664e099428bd2ba52c4cd6a3d7fcd` |
| Product 167 UI manifest | 1.0.0, build 2610141505 | `5a62a6372672db0503784c8363b04d232b3dc8bb3ce621ed63bb02a3504ed9f5` |
| Renderer `main.14812bab.js` | Stage reducer `[4678031,4679742)`, option reducer `[4679923,4681668)` | `85e1d5ec09ce2858edc90d7e190a8882fb1ea2044f08b62862da75d65b6ebf1d` |
| Profiles `6360.49064bb7.chunk.js` | Profile reader `[180785,181823)` | `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` |

Ranges are half-open UTF-16 offsets. REA 6.7.0 recorded the original wheel
functions and product factory in
`ev_97da3abb1f6920c084d56d64d02a8f3f2fdfd8e756dc82e3c06e0c59c342881c`.
The middleware manifest and entry were retrieved again and matched the
retained pins. The renderer entry came from the pinned product index.
[Middleware manifest](https://apps.razer.com/synapse/products/167/mw/manifest.json) ·
[Renderer manifest](https://apps.razer.com/synapse/products/167/ui/manifest.json)

Two isolated Chromium replays loaded the pinned middleware factory and
ran the original renderer reducers, wheel saver, writer and Profiles
reader. A local harness supplied reducer actions and kept hardware
application disabled. The six records cover stock, Distinct with the
saved acceleration flag, active independent Custom, an inactive linked
Custom curve, cycling down from Standard, and browser detection with a
saved application entry and high-resolution scrolling enabled. The reader
returned the exact stored wheel objects. Substituting another record's
checksum caused the reader to skip that record and report a warning.

Stock enables five wheel modes for cycling. It also retains an inactive
Custom mode with settings for each direction. The custom renderer slider
at `[5117750,5118240)` declares integer tension 0–100 and step counts 8–96.
The independent test record saves tension 0 and 100 and step counts 8 and
96 in opposite directions, along with distinct curve points. The wheel
saver preserves the acceleration preference after leaving a mode that can
use it. The renderer's option at `[5102960,5103230)` enables that control
for Smooth mode. Linux wheel motion, browser detection, physical output,
firmware, receiver, Bluetooth and the installed Windows UI are separate
verification steps. The only Razer device in the Linux observation was
the wired original Naga Pro `1532:008f`.

[Six-record export fixture](../../crates/razinux/tests/fixtures/naga-v2-pro-wheel.synapse4)
SHA-256 `74d92fd27fe7f42d2fe137bd6ae8def6362f04a2a87cfaab371b0078c732e148`.

The native 1280 × 800 Linux desktop selected the independent Custom record
from the full export and imported it with devices disabled. The preview
showed both saved polling rates and kept the mouse unassigned. The private
resident reopened the exact same workspace after restart, including both
custom directions. Desktop receipt SHA-256 `7a0dad267ed32ea2f201c41caaa7789437cc227652c7bb055aa6938ba8ed2b83`.
