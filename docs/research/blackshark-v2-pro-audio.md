# BlackShark V2 Pro (2020) Windows audio processing

The pinned product 1320 package contains distinct stream and mode processors
for playback and an endpoint processor for the microphone. All three classes
activated in an isolated Windows lab and returned their registration
properties. The capture covered class loading and metadata. Audio processing,
endpoint activation and Linux output equivalence remain open.

## Package and endpoint binding

The [vendor catalog](device-catalog.md#blackshark-v2-pro-2020) pins the
Synapse middleware build and outer installer 3.2.3.0. Offline extraction
followed the outer NSIS package into the WiX attached cabinet, MSI and nested
driver archive. The cabinet, MSI and payload cab matched the lengths and
SHA-512 fields in the extracted WiX bundle manifest. No installer ran.
The private extraction receipt SHA-256 is
`ee0e57fdc65ba9416564792be5d5a17ddac74adbc466b1514ff34a8cb9735d9c`.

| Artifact | SHA-256 |
| --- | --- |
| Outer installer | `d886eef784e9118e7718ad2ea4f621c416178b7ea64cbbe975896a644f3cf446` |
| `driver.zip` | `96bf5b4161163951a306a528429b5b7556eb02ca4412348f6523b27ebe71db9f` |
| `THXUSBAPO.inf` | `f3520aa30fbbc8ab462ec8cfffa82af1dff703a66c14fb9b09d3b8f5d901e39c` |
| `THXRTAPO.inf` | `bc5764a46da67fe60b6c9b512c9199d5ca6f60b2d057131b418103fa18f70287` |
| `THXOutAPO-SSE2-v3.dll` | `8ff78de3c7ca571119a5a343eaf2b15b99faace30d31881d586a4f4e4189d18c` |
| `THXMicAPO-SSE2-v3.dll` | `ae79c59296c40b84e89f05fc3278541090fe9ce77511c70a310bfc5ae4a324c3` |
| `thx_spatial.conf.json` | `dca31bfc186acef508fd1776eafb596dcbed8c33ea80f76f8711ec6fa69730e6` |

The USB extension INF binds `USB\VID_1532&PID_0528&MI_00`. Its Components
section declares APO, service and per-product configuration components. Its
render section names the stream and mode effect classes for Default mode.
The capture sections name the microphone endpoint effect class. The render
endpoint also carries the product-specific `thx_spatial.conf.json` path.
The package uses `THXOutAPO-SSE2-v3.dll` as its filename and the PE
description is `THXOutAPO-AVX2-v3`. Both output and microphone DLLs expose
version resource values 3.0.0.0 and 3.2.3.0. The package version and file
digests identify the tested binaries. Device, service and actual CPU
requirements still need separate runtime observations.

## Recovered playback boundaries

REA 6.7.0 and Ghidra 12.1.4 resolved the named playback exports in the
extracted DLL. The bundled playback PDB matched the PE debug GUID and age.
Its SHA-256 is
`5b25cf5eaff22382253b1885cc9f76515ebb3ffdc0f782ca0f11f8ff4b30a977`.

| Export | Address and REA evidence |
| --- | --- |
| `DllGetClassObject` | `0x180029e80` · `ev_e62dbd49a19e20c249d5bcc93f1975a380ca07c063bcb1a59a639ceeb2010a49` |
| Stream effect `Initialize` | `0x1800549b0` · `ev_bd063f9d8418ae9afb7b4b31babeb1c63406b27dba676ce72a6d32a37451a114` |
| Stream effect `LockForProcess` | `0x180051590` · `ev_ae0e854c12d9c1677597b7b2f6b9c244a67c2eb502c9e5582d2b63a9694feea9` |
| Stream effect `APOProcess` | `0x1805059f0` · `ev_313a3b5db085258b2a0371d7f0ff7be42150b2940479d687f27097f767fb5f59` |
| Mode effect `APOProcess` | `0x180503950` · `ev_1165ad8526d8a51dfa262bf9199fba4b25e26fb1e3ad7d3e5cd804d327cd3d90` |
| Mode effect Default `Process` | `0x1805044e0` · `ev_d43ef078e3a06404c01b2438ccf48a4ec4889f58acc2dca0eb6bab888b06a208` |

After base initialization succeeds, the stream effect checks for an
88-byte system-effects initialization record. Its recorded error branches
distinguish the older layout and other lengths. The mode effect dispatches
to its own `Process` routine for valid input and the Default processing
mode GUID declared in the INF. In the recovered block path, that routine
writes incoming interleaved floats into per-channel buffers, copies two
buffered samples back into each output frame, and dispatches processing
when the frame counter wraps modulo 512. The 512-frame schedule belongs
to this branch. Measure end-to-end latency and stream startup behaviour
independently. The Windows
system-effects initialization and buffer interfaces define the host
contract for a future processing probe.
[Initialization layout](https://learn.microsoft.com/en-us/windows/win32/api/audioenginebaseapo/ns-audioenginebaseapo-apoinitsystemeffects2) · [Processing interface](https://learn.microsoft.com/en-us/windows/win32/api/audioenginebaseapo/nf-audioenginebaseapo-iaudioprocessingobjectrt-apoprocess)

## Measured Windows activation

A standalone Rust probe ran in the owned Windows 11 lab at build 26300.
The guest checked the stage hashes, found zero present Razer devices and
found none of the three class registrations in the COM registry.
The probe used a process-local activation context and normal in-process
COM activation. All three classes returned class-not-registered before
the context was activated. In the context, the loaded module paths matched
the staged DLLs and each class returned both the configuration and
real-time processing interfaces.
[Registration-free COM](https://learn.microsoft.com/en-us/windows/win32/sbscs/creating-registration-free-com-objects) · [APO registration properties](https://learn.microsoft.com/en-us/windows/win32/api/audioenginebaseapo/nf-audioenginebaseapo-iaudioprocessingobject-getregistrationproperties)

| Role | Class | Reported name | Registration flags |
| --- | --- | --- | --- |
| Playback stream | `C792E395-BD30-472D-9A2F-2783D7FAF812` | `CVSOutAPOSFXHost` | `0x0c` |
| Playback mode | `68650828-CA0F-4196-9096-5F50931AF10A` | `CVSOutAPOMFXHost` | `0x0e` |
| Microphone endpoint | `868989EE-5D2F-42AE-A7E4-EA830D24A684` | `CVSMicAPOMFX` | `0x0e` |

All three reported registration version 1.0 and exactly one input and one
output connection. Channel count, sample rate and processing latency still
need format negotiation and output measurements. The probe submitted zero
audio frames. The check found no installed class registrations after the
probe, removed the staged files, restored the owned VM to poweroff and
confirmed the host USB inventory was unchanged.

The private receipt SHA-256 is
`1d96c3f550bdd6ab85f80bd0994b586b8ba1b826542ac966483a8619eb4f7fe8`
in `blackshark-v2-pro-apo-current/guest`. It includes the source file hashes,
Windows version, module paths, returned names and flags.

## Output acceptance

A reference capture still needs the actual endpoint, loaded component and
service identity, selected processing mode, complete settings and negotiated
media format. Capture bypass and processed output from the same input at
recorded gain and routing, with frame timing and repeatability. Compare
against an independent Rust/Linux implementation on an observed Linux audio
interface. [DSP acceptance requirements](validation-evidence.md#audio-and-dsp-equivalence)
