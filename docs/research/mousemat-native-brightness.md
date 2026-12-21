# Mouse mat native brightness reference investigation

The pinned [mouse mat reference artifacts](mousemat-saved-lighting.md) were
inspected further to trace saved brightness changes to the native device
boundary. REA 6.7.0 used Ghidra 12.1.4 with its scoped provider readiness
confirmed. Doctor result SHA-256
`8666dbb8f1e56c1e234af6f942ab40214677198f6c330603986ffee20c4cd2ba`.

## Middleware device request

The original brightness task enters the following exported runner functions
in the exact writer chunks documented in the saved-lighting study. The source
ranges are end-exclusive. The original task was replayed twice per model with
device dispatch enabled and an inert queue capturing the original bound
runner arguments. The runner was not executed against hardware. The original
seven slider/toggle actions queued effective brightness percentages
25, 0, 0, 0, 100, 0 and 100. The stock old level was 66 or 100 according to
the original stock export. Every dispatch used the normal-skippable setting
queue, omitted the region, supplied no on-board slots and disabled the force
flag. The original saved toggle and percentage remained distinct.

| Product | Export | Runner | Source range |
| --- | --- | --- | --- |
| 3072 | `Vb7` | `xe` | `[1764763, 1767499]` |
| 3073 | `Vb7` | `xe` | `[1764773, 1767509]` |
| 3074 | `M1b` | `He` | `[1721468, 1724204]` |
| 3076 | `Vb7` | `xe` | `[1764769, 1767505]` |
| 3077 | `gom` | `He` | `[1593516, 1596197]` |
| 3078 | `Vb7` | `xe` | `[1764781, 1767517]` |
| 3080 | `Vb7` | `xe` | `[1764763, 1767499]` |

The runner's recovered normal branch reads slot 1 brightness and uses the
current runtime device-type brightness configuration when the region is
unspecified. It delegates to `rzDevice.getBrightness` and
`rzDevice.setBrightness`. Further branches use the Chroma brightness,
per-device managers or other configured device types. The physical mat
protocol, dynamic runtime type and effective region have yet to be verified.

- Native runner module projection SHA-256 `14a5d534448eb7f8e0dc73cd2172cbfc7db315ee384e889ad82a421020dc5cd2`.
- Native runner function ranges and hashes SHA-256 `93e0fd27644db891ee67db975d555a1e1321931c7e351e4531095a7aacdf03cc`.
- Original dispatch replay SHA-256 `81202a53a7e683b3ed81b08773eb05c7dd7d7fa32c5a5d94e8e2ada1ceac82f1`.

## Firefly Hard Edition Windows driver

The original pinned `RzDev_0C00.sys` SHA-256
`61b7f244fdf519a7c936e5b5d8120dd18c543ff4f2fb51f35572b18e2d0a1e3a`
was inspected with REA at the driver entry and WDF initialization routines.
The static evidence follows the entry through the WDF binding routine and the
driver object initialization with registered callbacks. The callback at
`0x14000c06c` releases the matching driver context. The recovered initialization
code establishes no mouse mat USB setting report format.

| Address | REA evidence |
| --- | --- |
| `0x140006af8` | `ev_5b725ebc81c36df8b8bfbcdd2c2b11b67d5303dc92da9bca58df5b49b4ccf1c4` |
| `0x140006b24` | `ev_6bce8a5190054db32e7693080665ccd6b40d1777c2edddf0412dba72b69c918d` |
| `0x14000d000` | `ev_3562cfe8f88cad0acc8ede5d5436c37e0234a6a707e67a40a1b262f2df4f68a0` |
| `0x14000c06c` | `ev_56841ac0ee9315d44eb73126262648d72d3caa5c0b7c134ae84d967050c4cd3e` |

Before implementing physical mouse mat settings, the exact device protocol
class and report encoding require further recovery and independent validation
against a physical device or a recorded vendor transaction. The current Rust
editor therefore retains the measured saved profile behaviour only.
