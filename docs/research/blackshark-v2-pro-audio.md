# BlackShark V2 Pro (2020) Windows audio processing

The pinned product 1320 package contains distinct stream and mode processors
for playback and an endpoint processor for the microphone. All three classes
activated in an isolated Windows lab and returned their registration
properties. The playback stream effect also returned a reference signal
unchanged with empty effects settings on a virtual endpoint. Enabled
processing on the Razer endpoint and Linux output equivalence remain open.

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
output connection. The activation probe submitted zero
audio frames. The check found no installed class registrations after the
probe, removed the staged files, restored the owned VM to poweroff and
confirmed the host USB inventory was unchanged.

The private receipt SHA-256 is
`1d96c3f550bdd6ab85f80bd0994b586b8ba1b826542ac966483a8619eb4f7fe8`
in `blackshark-v2-pro-apo-current/guest`. It includes the source file hashes,
Windows version, module paths, returned names and flags.

## Measured pre-initialization format queries

REA traced the four playback format entry points below in the same pinned
output DLL. Each calls the corresponding
`CBaseAudioProcessingObject` method. The stream initializer's recovered
Default-mode branch reads the discovery flag and queries the supplied
Windows endpoint collection by index. The endpoint lookup is reachable in
discovery mode. [Initialization layout](https://learn.microsoft.com/en-us/windows/win32/api/audioenginebaseapo/ns-audioenginebaseapo-apoinitsystemeffects2)

| Playback entry point | Address and REA evidence |
| --- | --- |
| Stream input format | `0x180056620` · `ev_6f98da300637744c04350e23de886b57f9d313d0f877f66a9ac3baf5b9a8e724` |
| Stream output format | `0x180057640` · `ev_7b997353d9968f700b71058ad769556aded05c9fcf86b0d0ff5b46eea936f017` |
| Mode input format | `0x180036410` · `ev_10fc59e06bf1a58798ec482ac8fd27bd797bbddc98ab51f0c41478bc97fc8a07` |
| Mode output format | `0x180037470` · `ev_00373f19d2a961a3c6d7b27d0b42b9fe0562662091cc4261466f73cc4a056e8c` |

A second registration-free run on Windows build 26300 called both format
methods on each pinned class before initialization. The Rust probe supplied
synthetic media descriptors and recorded the raw HRESULT and returned
descriptor. `S_OK` accepted the requested descriptor at this stage.
`S_FALSE` returned a suggested descriptor. Each direction was queried
independently against the original opposite descriptor.
[Input query](https://learn.microsoft.com/en-us/windows/win32/api/audioenginebaseapo/nf-audioenginebaseapo-iaudioprocessingobject-isinputformatsupported) ·
[Output query](https://learn.microsoft.com/en-us/windows/win32/api/audioenginebaseapo/nf-audioenginebaseapo-iaudioprocessingobject-isoutputformatsupported)

| Requested input and output | Stream effect | Mode effect and microphone |
| --- | --- | --- |
| Matching mono float32 at 48 kHz | Both `S_OK` | Both `S_OK` |
| Matching stereo float32 at 48 or 44.1 kHz | Both `S_OK` at each rate | Both `S_OK` at each rate |
| Eight-channel to stereo float32 at 48 kHz | Both `S_OK` | Both `S_FALSE`. Suggested stereo input and eight-channel output. |
| Stereo float32 from 44.1 to 48 kHz | Both `S_FALSE`. Suggested 48 kHz input and 44.1 kHz output. | Same suggestions |
| Stereo PCM16 to float32 at 48 kHz | Input `S_FALSE` with float32 suggested. Output `0x887d0003` (`APOERR_FORMAT_NOT_SUPPORTED`) with no descriptor. | Same results |

The format-query run found three Windows endpoint entries and zero present
Razer devices. Its discovery test was skipped because it queried all endpoint
states. The probe submitted zero audio frames.

The private receipt SHA-256 is
`22ebbf5b8a8025790ad2c8003b66a3873cb3ba48bf2354b3ee659cb3eba6e905`
in `blackshark-v2-pro-apo-format-current/guest`. It pins the two vendor
DLLs, the probe and its activation manifest alongside the raw results.

## Measured stream discovery with no active endpoint

The next registration-free run queried active render and capture endpoints
separately. Windows retained two render entries and one capture entry, all
with state `0x4` (`DEVICE_STATE_NOTPRESENT`). Two IDs matched the lab's
nonpresent generic High Definition Audio speakers and microphone in the PnP
inventory. The second render entry had no matching audio endpoint PnP record.
Both active collections were empty. The default console render lookup
returned `0x80070490`.
[Endpoint state definitions](https://learn.microsoft.com/en-us/windows/win32/coreaudio/device-state-xxx-constants) ·
[Endpoint enumeration](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdeviceenumerator-enumaudioendpoints)

The playback stream probe passed the actual empty Windows active render
collection, index zero, the Default processing mode, two in-memory property
stores and the discovery-only flag in the recovered 88-byte initialization
record. Windows returned `0x80070057` (`E_INVALIDARG`) for
`IMMDeviceCollection::Item(0)`. The pinned `CVSOutAPOSFXBase::Initialize`
returned the same HRESULT. This is measured failure at the missing endpoint
boundary. Successful initialization and DSP output require separate tests.

The guest again reported zero present Razer devices, zero installed THX class
entries and zero processed audio frames. The private receipt SHA-256 is
`2baba0a00986e9c2cb901690a39546f9d539e56b0ee571b17af855126d285b00`
in `blackshark-v2-pro-apo-endpoint-current/guest`.

## Measured stream discovery with a virtual endpoint

A subsequent isolated run enabled the owned lab VM's High Definition Audio
controller with the Null backend and host audio input and output disabled.
The generic Windows speakers and microphone changed to `DEVICE_STATE_ACTIVE`.
The speakers were the only active render endpoint and matched the default
console render endpoint. The guest found zero present Razer devices and zero
installed THX class entries.
[Virtual machine audio configuration](https://docs.oracle.com/en/virtualization/virtualbox/7.2/user/working-with-vms.html)

The pinned stream effect returned `S_OK` for Default-mode discovery
initialization with that render collection, the endpoint's read-only Windows
property store and a separate empty in-memory effects property store.
`GetLatency` and `GetInputChannelCount` both returned `S_OK` with values
of zero before `LockForProcess`. These are pre-lock values. The probe submitted
zero audio frames. The VM returned to poweroff with its original audio
configuration and the same Linux Razer USB inventory. A locked processing
run, measured latency and an actual Razer endpoint with its effect settings
remain separate acceptance steps.

The private receipt SHA-256 is
`ec4b95fa956c187920d76788157d60ada41c5e4c1af2104545286c84373cd409`
in `blackshark-v2-pro-apo-discovery-current/guest`.

## Measured stream output with empty effects settings

The isolated virtual-speaker run repeated Default-mode initialisation with
the discovery-only flag cleared. It supplied the Windows endpoint's read-only
property store and a separate empty in-memory effects property store. The
pinned stream effect returned `S_OK` for `Initialize`, `LockForProcess` and
`UnlockForProcess`. The process-local Rust probe supplied one stereo
float32 input and one stereo float32 output at 48 kHz, with separate aligned
buffers. No system audio stream was opened.
[Connection descriptor](https://learn.microsoft.com/en-us/previous-versions/dd408131(v=vs.85)) ·
[Processing interface](https://learn.microsoft.com/en-us/windows/win32/api/audioenginebaseapo/nf-audioenginebaseapo-iaudioprocessingobjectrt-apoprocess)

All six 256-frame calls returned 256 valid frames. All 3,072 output samples
matched the input bits, including the first impulse and the quiet blocks.
The probe independently reconstructed the stimulus and checked the buffer
guards after each call. The input and output interleaved little-endian float32
SHA-256 was
`6633409b42b30871e8f1d41b35539965501f2605e05c3a93dc6f1a991d90713a`.
The vendor latency getter returned zero after lock. This was the stream
effect's baseline with empty settings on the virtual speakers. The enabled
effect response and end-to-end latency still need measurement.

The private receipt SHA-256 is
`c0778c1c0747b0134cb8f48db0d013d80fa5966ca6cdd8b1b76a0a396eaac789`
in `blackshark-v2-pro-apo-signal-current/guest`. It includes every input
and output sample plus the pinned hashes. The guest contained zero Razer
devices and zero persistent THX class entries. The VM returned to its original
powered-off configuration and the Linux USB inventory matched the baseline.

## Mode effect requires product endpoint properties

The same virtual endpoint and empty effects store returned
`E_INVALIDARG` from the pinned Default-mode playback mode initializer.
The probe submitted zero audio frames for that class. This trial reused the
same endpoint, DLL, stereo descriptors and stimulus as the stream trial.

REA located `CVSOutAPOMFXBase::Initialize` at `0x180031d90`
(`ev_dfe408e3b812fe8dd4ef5686206f57736c2e4ad4685e1a111786bbb52b41c57f`).
The recovered 88-byte initialisation branch reads two `VT_LPWSTR` values
from the supplied endpoint property store. The keys at
`0x180515e00` and `0x180515e18` match the GUID
`D5E8F0AB-4DE6-4D91-AB21-68868DDA6A4A` with property IDs 0 and 1
in the pinned `THXUSBAPO.inf`. The render section sets them to the
`VSHP` device type and the installed path of the pinned
`thx_spatial.conf.json`. The recovered missing-string branch can return
the measured error. The exact branch taken in the empty-store run was
unobserved.

The private receipt SHA-256 is
`7f80d72d7ae6913d08e810f5d56353b68cccfa5c8cae2ab36e76145ea508c6ab`
in `blackshark-v2-pro-apo-mode-signal-current/guest`.

### Configured mode run on the isolated endpoint

The next probe supplied the two exact INF values through a memory property
store. It staged the pinned configuration file at a private guest path and
verified both values as `VT_LPWSTR` after reading them back. Its endpoint
adapter delegated ID and state to the observed Windows speakers. Property
store access through the adapter stayed in memory. The mode effect made
one read-write store request and no unsupported endpoint calls.

Initialisation returned `S_OK`. The first diagnostic called the mode's
latency getter before lock and terminated with an integer divide-by-zero
exception. Windows recorded DLL-relative fault address `0x2a83f` in the
exported `CVSOutAPOMFXBase::GetLatency` routine. The pinned machine code at
that address divides by a value converted from an instance float field.
The observed post-lock result matches 512 frames divided by the locked
sample rate. The corrected probe queried latency after a successful lock.
[Latency output units](https://learn.microsoft.com/en-us/windows/win32/api/audioenginebaseapo/nf-audioenginebaseapo-iaudioprocessingobject-getlatency)

Initialisation, lock and unlock all returned `S_OK` in the corrected run.
The mode reported two input channels and `106666` units of 100 ns after
lock, approximately 10.67 ms at 48 kHz. This agrees with the recovered
512-frame calculation. Each of six calls returned 256 frames flagged as
valid, but all 3,072 samples were zero. There was no impulse response to
time independently. The product config file was present, while the
system effects store was empty and there was no Razer endpoint. The
probe did not configure a vendor service. The reason for the zero output
remains unverified.

| Private evidence | SHA-256 |
| --- | --- |
| Early latency call, `blackshark-v2-pro-apo-mode-diagnostics-current/guest` | `75ca0aafb0fdaec0fc33d40fd95a30e07ecfd4a139b0266eda4e7eec4c5c57cf` |
| Locked mode run, `blackshark-v2-pro-apo-mode-locked-current/guest` | `dbba959b9da8dbd1c3b7ba5fa94aff66fc50c53266104c18493b26b7c440db66` |
| Returned float32 vector | `f3cc103136423a57975750907ebc1d367e2985ac6338976d4d5a439f50323f4a` |

The isolated VM returned to its original powered-off configuration and
the host USB inventory matched the baseline.

## Processing mode control and service boundary

One VM boot repeated the configured mode experiment in separate processes
with the same pinned binaries, endpoint adapter, file, buffer layout and
1,536 stereo input frames. The only probe argument that changed was the
Windows processing mode GUID. The driver INF declares Default for this
effect. The direct Raw invocation served as a lab control.
[Windows processing modes](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/audio-signal-processing-modes)

| Mode | Returned samples | Post-lock latency getter | Read-write endpoint store requests |
| --- | --- | --- | --- |
| Default | All 3,072 samples zero | `106666` × 100 ns | 1 |
| Raw | All 3,072 samples bit-identical to input | `106666` × 100 ns | 0 |

Both returned six valid 256-frame buffers. Raw returned the first impulse
at frame zero in this direct call sequence despite the identical reported
latency. The getter and observed buffer timing are separate measurements.
REA located the non-Default pass-through branch in
`CVSOutAPOMFXBase::LockForProcess` at `0x18002a850`
(`ev_7fa8a446a174ec6a3c5fd7ed6158dc7bc1177d70e626909f296bcd9b798c97e9`).
The latency getter at `0x18002a7f0` divides by the negotiated rate
(`ev_4a9624d15482a6cfe5acc47eb549e5d22fb57e0be6d7041520816e34b5c48264`).

The pinned driver archive also contains the THX service, helper and setup
components. `THXRTSVC.inf` invokes the managed `VSSrvInit.exe` installer.
REA's PE/CLI inspection of `Program.Main` (method token `0x06000001`)
found service lookup and startup calls and the `vssrv` string
(`ev_f3f1812954d6efaf84a2d712591feac298c5be8969eda47a821e2b2d2c855696`).
The native service's PDB matches its PE debug GUID and age.

| Service artifact from the pinned archive | SHA-256 |
| --- | --- |
| `VSSrv.exe` | `35d5d89574a58b4eb044936e41aea315af77626ae76c6a78e18e3f5a9c6cc388` |
| `VSSrv.pdb` | `5dd5d31027d23dd39667399d19ef3c525af25e2110895a14998e1e49038065ec` |
| `VSSrvInit.exe` | `c63ac665ae0a8b8834f091a0c4b495a46d39457c76150ecfc10ce12a9fc987b2` |

REA recovered two methods on the service's `CVSSrvOutMFXAPO` class.
Both read from the same keyed service record. `GetProcessingState`
returns a state value. `GetParams` zeroes a 256-byte output region and
fills parts of it with the record's parameter values. The separate
`CVSSrvTHXOutMFXAPO` class used by the asynchronous playback route is
described below. The lab probes did not exercise service calls at runtime.

| Service method | Address and REA evidence |
| --- | --- |
| `GetProcessingState` | `0x140066b70` · `ev_4a2107af6465f13e5742c6dbed7873bb12da10095525415af690c82e08d13752` |
| `GetParams` | `0x1400674a0` · `ev_c5d864cc807274410a07ac991a3fb168c1b1d4125cabd385f962232ac4883a7e` |

The isolated Windows inventory at build 26300 found zero matching THX
services and processes, none of the tested APO class registrations, no
service AppID registration and no config at the product install path.
The comparison passed the file privately to the APO. Nothing in that run
measured what the installed service sends for the actual BlackShark endpoint.
[Windows service inventory interface](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-service)

| Private evidence | SHA-256 |
| --- | --- |
| Default and Raw comparison, `blackshark-v2-pro-apo-mode-control-current/guest` | `ea5242820e750209a1e6fa0b8fb6ab1e0fdb0cbb2a7777d23907a83cde4c111a` |
| Windows service inventory, `blackshark-v2-pro-thx-service-current/guest-inventory` | `bd638a14619e448d420653413b3d4cb61452ae7702bb6ef45e6e7686dfea7068` |

### Playback state source

REA traced `CVSOutAPOMFXBase::AsynchronousEventLoop` at
`0x18003f610`
(`ev_dc901e8afaf00d9044b6f6c4fb5ddd16aab094d04f3d6011bba59590e5dc8032`).
It requests local-server COM class
`79CCF603-F1D0-48F3-A355-F17CAE0DA827` with the
`IVSSrvTHXOutMFXAPO` IID `D005A1D6-70C7-4B81-982B-97183D8B8B80`.
The matching PDB names and bytes identify the same IID in both pinned
binaries. The service-backed getter calls `GetSystemState` and passes
the returned bytes to the `thx::sa::State` parser. The recovered
property-store path reads `PKEY_THX_State_Binary`, property ID 7 under
`D5E8F0AB-4DE6-4D91-AB21-68868DDA6A4A`. It expects a `VT_BLOB` and
calls the same parser. The lab's empty-effects run supplied no captured
state blob.

| Playback state boundary | Address and REA evidence |
| --- | --- |
| APO service-backed `GetState` | `0x180049320` · `ev_114cf5520f048834a79efa4d41c2646b83e6b42221f82f3175b2993f39243ec4` |
| APO property-store `GetState` | `0x18004a930` · `ev_ff45f8942bb6abe7dda6b21f0e70daeb5d4b9811c58ab42c41cea6df78b11b80` |
| `CVSSrvTHXOutMFXAPO::GetSystemState` | `0x140071ca0` · `ev_84989a6fe1803fd137d0849751d9421ced533f0c811a3517d78a77db41d9096c` |
| `CVSSrvTHXOutMFXAPO::NotifyAPOInit` | `0x140073ad0` · `ev_3777caf832d9201d9cb3d2e2c38f7d288c22786f02406264e3d020a870b8c5ba` |

### Why the direct Default-mode probe returned silence

The recovered Default `Process` body at `0x1805044e0`
(`ev_d43ef078e3a06404c01b2438ccf48a4ec4889f58acc2dca0eb6bab888b06a208`)
contains a direct input branch and a stream mixing branch. The latter clears
the eight internal input lanes for each frame and adds samples only from
active stream slots. It runs block processing every 512 frames.

A repeat of the Default and Raw comparison read the relevant fields of the
owned probe's live COM object at the pinned offsets. The read-only probe
confirmed the offsets against the locked 48 kHz stereo format before reading
the counter, slot table, active bytes and processor pointer. The Default
object had a processor and 16 allocated slots, with all 16 inactive. The
counter alternated between 256 and zero across the six 256-frame calls.
Those readings match the recovered stream mixing path. It received no
active stream input in this probe, so the nonzero stimulus supplied directly
to the mode interface did not populate the input lanes.

Raw allocated neither the slot table entries nor a block processor. Its
counter stayed zero and the signal again passed through bit-for-bit. The
absence of the installed service was measured separately. The following
paired run tested the missing connection with the same virtual endpoint.

| Observed field | Offset in the pinned Default-mode object |
| --- | --- |
| Frame counter | `0x1424` |
| Sixteen slot pointers | `0x1428` |
| Stream mixing branch flag | `0x14a8` |
| Active flag | `0x14` relative to each slot object |
| Block processor pointer | `0x15a8` |

The private receipt SHA-256 is
`5ab512a36ddee470950d7f3f5582aeffab2a9431221706f35321e4f0c7f62c5d`
in `blackshark-v2-pro-apo-stream-slot-current/guest`. The VM returned to
its original powered-off configuration and the Linux USB inventory matched
the baseline.

### Paired Default-mode signal with an active slot

REA traced the shared process-local map. The mode effect's
`LockForProcess` inserts an entry by software I/O device ID.
`CVSOutAPOSFXBase::ConnectMixerBypass` looks up that ID and calls
`CVSOutAPOMFXBase::ConnectMixerBypass`, which searches the 16 slots to
attach the stream. This path connects the stream and mode effects inside
the host process.

| Method | Address and REA evidence |
| --- | --- |
| Stream `ConnectMixerBypass` | `0x180059250` · `ev_052e260b8d7195fd91f7ac4d6b74882cb89058fe5f7e72172038dea8f278ad81` |
| Mode `ConnectMixerBypass` | `0x180044ae0` · `ev_ab4588ace8e6754557ab60fb411c0f9fe2e4c1eb9db028c64dbb207d1c34dc88` |

The isolated probe locked the mode effect first and the stream effect
second. Both used the same Windows software I/O device ID and Default mode.
One mixer slot changed from inactive to active after stream lock. The
probe passed each stream-effect output buffer to the mode effect and
recorded both outputs plus the slot count after each call.

All six paired 256-frame calls returned valid buffers. The first stream
buffer replaced the first stereo impulse with samples near `1e-6` in
magnitude. Across the six stream buffers, the other 3,070 samples matched
the input bit-for-bit. The mode output began with 512 zero frames and then contained the impulse at frame
512. Its first nonzero pair was approximately `(0.12488435, -0.06244218)`.
Aligning the output to the original source by 512 frames gave a maximum
absolute sample error of `0.000348869`. A pure delay therefore captures the
alignment and leaves a measured residual. The observed 512-frame delay
agrees with the post-lock getter for this route.

This establishes a nonzero reference for the isolated virtual endpoint,
the supplied product config and empty effects settings. Enabled effect
settings, repeatability across stimuli and real hardware, and independent
Rust/Linux equivalence still need verification.

| Private evidence | SHA-256 |
| --- | --- |
| Paired run, `blackshark-v2-pro-apo-paired-current/guest` | `1a254d3e549c808d0ee45a6e262a858e201b4a4601c2de8236f61d9c2cb56143` |
| Interleaved float32 mode output | `07b22c0be6d4d9088b81546946f1c5099a154a67d6118939e03a960eb2734ad4` |

### Repeated capture and independent Linux comparison

Seven fresh paired processes used the same virtual endpoint, pinned driver
and config, empty effects settings, stereo float32 at 48 kHz and six
256-frame calls. The inputs were silence, a left impulse, the same left
impulse again, a half-amplitude left impulse, a left impulse moved by 64
frames, a right impulse and the earlier mixed stereo signal. Each process
activated one stream slot. The repeated left impulse outputs were
bit-identical. The mixed stimulus output also matched the earlier
independent VM boot bit-for-bit.

An independent Rust program used the measured left and right impulse
responses to predict held-out output by stereo convolution. It calibrated
with the first left impulse, right impulse, silence and the observed
512-frame delay. The remaining captures were comparisons. The half-level
and shifted impulse predictions matched both channels. The mixed
prediction's peak absolute error before float32 conversion was
`4.52e-9` on the left and `4.66e-9` on the right, with RMS errors of
`8.85e-10` and `8.66e-10`. The preselected diagnostic bound was eight
float32 epsilons at the calibration amplitude of 0.125 (`1.19e-7`).
That bound evaluates this stimulus set and does not establish a hardware
or enabled-effects acceptance tolerance.

The float32 Rust prediction traversed an isolated PipeWire 1.6.12 graph
on Linux. The capture and playback streams negotiated F32LE at 48 kHz
with FL and FR, with exactly two active links and zero physical devices.
A silence prefix allowed both links to start before the channel markers.
Markers immediately before and after the prediction identified the whole
1,536-frame window. Every captured sample matched the supplied Rust
float32 samples bit-for-bit. The captured vector's peak absolute error
against the matching Windows vector was `7.45e-9` on each channel.
This measures the Linux PipeWire transport and calibrated prediction for
the empty-settings reference. Hardware routing and enabled effects remain
outside this comparison.
[PipeWire audio stream tool](https://docs.pipewire.org/page_man_pw-cat_1.html)

| Private evidence in `blackshark-v2-pro-apo-response-current` | SHA-256 |
| --- | --- |
| Seven Windows runs | `b086047280f5eae4a84d6ab3728ae5b917dce002b39eebb25993d732fb71d6cc` |
| Rust comparison | `bd4f0c6c2421c900a2976f73ed231d5a4f0983dd45d45a0de4bafa2d72d1b0f2` |
| PipeWire receipt | `ba55c92cc07e9f3abe2f38dfcde25351ba2642508f2b225f8006785109f5a48d` |
| Active PipeWire graph | `0e8c838369c67550a6b52f14c16054edbe021feec2f75ed672af438c57cd1cd4` |

### Measured property-state spatial toggle

The matching PDBs locate the generated `common_definitions.proto` table
in the pinned APO and THX service. Both binaries embed the same 1,807-byte
descriptor at file offsets `0x545a10` and `0x2a8080`, respectively.
Its SHA-256 is
`e443dae2aa6cec20fe185acae6b96b5cdcb1f22ebdc1fd791f7d4f4e8793b313`.
The decoded `thx.sa.State` lists `sequence_number` as field 1 and
`spatial_enabled` as Boolean field 2.

Three fresh paired Default-mode processes used the same virtual endpoint,
pinned config, 48 kHz stereo stimulus and 1,536 frames. A probe-local
memory property store supplied no state, a minimal sequence-1 state with
spatial disabled, or the same state with spatial enabled. Both fixture
states were encoded and checked against the recovered descriptor.
The store recorded one state read in each case and returned the exact
staged bytes in both configured cases. It recorded zero state writes.
[Windows property store reads](https://learn.microsoft.com/en-us/windows/win32/api/propsys/nf-propsys-ipropertystore-getvalue)

All three returned the same output vector, including the 512-frame delay.
The interleaved float32 SHA-256 was
`07b22c0be6d4d9088b81546946f1c5099a154a67d6118939e03a960eb2734ad4`.
This establishes a live property read and a zero output difference for
the minimal Boolean toggle under these conditions. It leaves the active
spatial configuration and its acoustic response open.

A diagnostic repeat also found the asynchronous loop's initialized-state
byte at zero for all three cases. REA recovered the rejection boundary in
`CVSOutAPOMFXBase::SetProperties` at `0x18004de40`
(`ev_8eba791ef1dfdd9bcdd7741070b30d2156022e68571002785fc0327d487b4cec`).
It checks the number of repeated EQ values against the configured vector
length before copying the spatial Boolean. The minimal state supplies
no EQ values. The pinned headphone and speaker FastEqualizer sections
each declare 31 entries in their third-octave arrays.
`UpdateFromProperties` at `0x18004e590`
(`ev_fcdd23eedd6e3100d7c51cf1d7c131682280cefce0da391e413dd571df9f3b56`)
passes the stored spatial Boolean and curve to the signal-flow engine.

| Private evidence | SHA-256 |
| --- | --- |
| Descriptor provenance, `blackshark-v2-pro-thx-service-current` | `27d5fa879e41c0c7b7aa71be4aa094fd502a5bf093df7e8c03a3c9c9d0372a6e` |
| Property-store assay, `blackshark-v2-pro-apo-spatial-state-current/guest` | `dce935fca7924caafa0980ef5645b53874ae1153c793134c1672b6968e7a0be0` |
| Read-only state diagnostic, `blackshark-v2-pro-apo-state-observation-current/guest` | `75d76add7765ea53af9223533972df9be98b5e0594fb184cca097e42baf4eb1b` |

### Effect state accepted by the APO

A separate run supplied a 31-value flat curve and the recovered
`Headphones` output value with the same sequence and stimulus.
Read-only inspection confirmed that the pinned object expected 31 bands.
The spatial-off state changed the initialized-state byte to one and left
the spatial Boolean at zero. Its output matched the empty-state run
bit-for-bit.

With the same curve and output value, spatial-on initialized the APO
and then the probe exited with `0xc0000005` before
`LockForProcess` returned. Windows recorded an access violation at
DLL-relative address `0x21c7b1`. The PE exception table and matching PDB
place it in `VSImpl2019`'s constructor at `0x180218f90`. The faulting
instruction reads a float in code that logs azimuth and elevation.
The fixture supplied no emitter positions. The cause of the access
violation and the configuration required for an enabled spatial response
still need separate evidence.

| Private evidence in `blackshark-v2-pro-apo-complete-spatial-state-current` | SHA-256 |
| --- | --- |
| 31-band spatial-state runs | `9daa366a73ea6c1c797b38bfba8c0ef635cdd39d8ae6124859c35724c1e0c968` |
| Windows fault record | `3aeea01d0aeb03ce945cb951cd0c3081c1b06ad415a4b4b19bf9d3b8d4d363e9` |

### Measured 1 kHz EQ gain

REA and the matching PDB identify the user-curve setter in
`THXSignalFlow::setUserEqGains` at `0x1803dbfc0`
(`ev_0944e41a86b8f5b0df3604b5029558681cc8dc9ee6ae6c830394beb165d4e5c3`).
The pinned headphone FastEqualizer section indexes the `1k` band at
17, with file limits of −12 and +12 dB. The following trial measured
three values inside that range on the virtual endpoint.

Three fresh paired processes each supplied spatial-off, `Headphones`
and a 31-value curve to the observed memory property store. The cases
differed only at the 1 kHz array index. The processor read the supplied
state and the live EQ vector contained 0, +6 or −6 at that index. All cases
returned 1,536 stereo frames from the same 48 kHz, 1 kHz sine wave. The
sine amplitude was 0.0625 before processing. Projecting the last 384
output frames onto sine and cosine at 1 kHz gave the following
amplitudes and gains relative to the flat case.

| Value at 1 kHz | Amplitude per channel | Measured gain relative to flat |
| --- | --- | --- |
| 0 | 0.06250367 | 0 dB |
| +6 | 0.12343668 | +5.91077 dB |
| −6 | 0.03165026 | −5.91056 dB |

Both channels returned the same amplitudes for each case. The result
establishes a measurable vendor EQ response at one band on the isolated
endpoint. Cross-band response, the exact filter design, physical headset
output, and the equivalent Rust/Linux effect remain open.

| Private evidence in `blackshark-v2-pro-apo-eq-state-current` | SHA-256 |
| --- | --- |
| Three measured EQ runs | `6b8b360f3098886ebf62cc956057402f8393cd4985377338ba926e94be4f4e7d` |
| Per-channel amplitude verification | `c9c82e49485b39bf61a974dccad34149ae0b62a1de51ca9dc6174cf2c5783290` |

### EQ impulse response and filter structure

The same Windows setup processed a left-channel impulse of 0.125 amplitude
with a silent right channel. Three separate paired processes ran the flat,
+6 and −6 settings at 1 kHz with spatial off. The initialized-state check
passed in all cases. Each run returned 4,096 frames at 48 kHz. The first
nonzero output was at frame 512 and the right output stayed at zero. The
Windows clone returned to poweroff with its audio settings restored and the
Linux USB list unchanged.

The table gives the magnitude of the impulse spectrum divided by the flat
case at selected frequencies. The recorded windows end with nonzero
samples, so these are finite-window estimates.

| Frequency | +6 setting | −6 setting |
| --- | ---: | ---: |
| 708 Hz | −0.265 dB | +0.265 dB |
| 891 Hz | +3.175 dB | −3.174 dB |
| 1 kHz | +5.913 dB | −5.915 dB |
| 1,122 Hz | +3.182 dB | −3.181 dB |
| 1,413 Hz | −0.267 dB | +0.267 dB |

REA inspected the same product archive (3.2.3.0), APO SHA-256
`8ff78de3c7ca571119a5a343eaf2b15b99faace30d31881d586a4f4e4189d18c`.
The captures used the pinned config with SHA-256
`dca31bfc186acef508fd1776eafb596dcbed8c33ea80f76f8711ec6fa69730e6`.
The matching PDB assigns these FastEqualizer method names.

| Method | Address and REA evidence | Recovered behaviour |
| --- | --- | --- |
| `updateFilter` | `0x1803c3e90`, `ev_8cb72c3a4228311a213cbc4b612d2f98365581ed56abe02ccdb6e7140aabd691` | Builds the target vector, then calls `getFilterForEQTargets` and replaces the stored filter. |
| `getFilterForEQTargets` | `0x1803bf2a0`, `ev_3a1b92b4254fce7ea0b3e9f8f2c0991a5d231aae34dd39e01e87e8330e0d9777` | The recovered filter-construction loop includes adjacent-target means, row-by-vector products and sign-dependent second-order coefficients. |
| `getSectionQ` | `0x1803c0cd0`, `ev_1713dc7b25de0df8fee9cc0f2af68d4e4db54e7304ae1112818fd58d97ba307a` | Selects three stored coefficients and evaluates a quadratic in the magnitude passed from the filter builder. |

An exploratory fit tested stable rational filters of orders 2, 4, 6, 8
and 12 using the first 1,024 samples after the common delay, with the
measured flat impulse as input. On the separate 1 kHz tone capture, the
best peak sample errors were 0.00663 (+6) and 0.00335 (−6). Both exceed
the diagnostic threshold of `1.19e-7` at the chosen input scale. This
assay ruled out those fitted approximations under the stated lab bound.

| Private evidence in `blackshark-v2-pro-apo-eq-impulse-current` | SHA-256 |
| --- | --- |
| Three measured impulse runs | `cca8119a45bfe0052810125f3314c2a1e24aebc96c0f137c3271bbba0b76e881` |
| Frequency and held-out verification | `e9e55a6bc10f332c7ab30f9012c316ae4090ca756508f35ea4a05b047f61e0be` |

### Independent Rust EQ prediction

The PE instructions at `0x1803bf9dd–0x1803bfab6` and the matching PDB's
`pow` and `tan` symbols resolve the remaining gain and centre-frequency
arithmetic in the filter-construction loop. The linear amplitude uses
`10^(abs(gain_db)/20)`, and the transformed frequency uses the tangent of
π times the geometric mean of the band's bounds divided by the sample rate.
The pinned headphone table has 31 matrix rows of 61 entries and seven
section-specific Q polynomials. Its default polynomial covers the other
sections. This inspection resolves the steady-state section construction
for the tested, in-range headphone targets. The software's live parameter
transition and out-of-range behaviour still require measurement.

A private Rust harness independently builds and applies the cascade with
coefficients read from the pinned local configuration. It compares two
routes. The first passes measured flat Windows output through the Rust
cascade to isolate the EQ. The second convolves the original input with
the independently recorded flat baseline from the earlier
[paired-output assay](#repeated-capture-and-independent-linux-comparison), then
applies the Rust cascade. It uses no enabled-EQ capture in its prediction.
The measured-flat route compares the entire output after frame 512. The
calibrated route compares the next 1,024 frames, the length of the
independent baseline after the common delay.

A subsequent Windows VM run used distinct stereo mixtures of tones with
an impulse on each channel at frame zero. Three fresh paired processes
used the same 48 kHz input over 4,096 frames. The memory state read and
the inspected live 31-value curve matched each staged setting with
spatial off. The changes from flat were as follows.

| Curve | Band changes from flat |
| --- | --- |
| Mixed | +3 dB at 125 Hz, −4 dB at 800 Hz, +9 dB at 4 kHz and −5 dB at 12.5 kHz |
| High | −9 dB at 10 kHz, +10 dB at 16 kHz and −6 dB at 20 kHz |

| Windows assay | Peak absolute sample error, measured-flat input | Peak absolute sample error, independently calibrated input |
| --- | ---: | ---: |
| 1 kHz band impulse | `4.62e-9` | `4.62e-9` |
| 1 kHz band tone | `3.73e-9` | `6.63e-9` |
| Mixed multiband curve | `3.73e-9` | `6.75e-9` |
| High multiband curve | `3.73e-9` | `6.69e-9` |

Values are maxima over both output channels and, for the single-band
assays, both gain signs. Each is below the diagnostic bound of
`1.19e-7` at the stated stimulus scale. The calibrated route establishes
sample agreement for a Linux-hosted Rust harness for these settings and
format. It leaves other sample rates, DSP settings beyond this EQ and
physical headset output open.

| Private evidence | SHA-256 |
| --- | --- |
| Multiband Windows results, `blackshark-v2-pro-apo-eq-mixed-current/guest` | `3be06418e0e70ce3c0f92647ec1d94892a0dd6cf89d9f194dd26fbfeac5c91e7` |
| Multiband Windows probe executable | `bdc9c7dfa469748bb7e584c797fc4ccb1e1966573dcef902922b9a1f8eb41934` |
| Rust harness, `blackshark-v2-pro-apo-eq-impulse-current` | `17752e7b1ec73a140130bbf81b52574d0169441cebea46c9092444c9ef73ab14` |
| Input and receipt verifier | `02c4c9c7ac768337a350ea6a394d4b5a0816ff6373458a0268325a6fa8edd25f` |
| Combined Rust comparison | `d56397148619a50cb26b641d2f337ed3f965ebb375558a6e7d86320c00514f17` |

### Live PipeWire EQ stage

The independent section builder also ran inside a Rust LADSPA plug-in
loaded into the PipeWire 1.6.12 filter chain. An isolated server used a
dummy driver, 48 kHz stereo and a 256-frame quantum. The graph had four
active links connecting the source, EQ input, EQ output and capture.
No hardware devices appeared in the graph. The plug-in built the
sections from the pinned configuration before processing and kept
separate state for the two channels. [PipeWire filter chain](https://pipewire.pages.freedesktop.org/pipewire/page_module_filter_chain.html)

The real-time callback took the measured flat Windows output as its
input, and the captured 3,584 aligned frames matched the enabled Windows
EQ capture bit-for-bit for the mixed curve. The high curve had a peak
absolute sample error of `4.66e-10` on the left and zero on the right.
A second fresh graph returned identical compared sample hashes for
both settings. Playback startup alignment varied across runs, so the
capture offsets establish alignment only. The experiment verifies the
EQ stage on a live Linux graph. Product routing and lifecycle,
headset hardware, and enabled effects beyond EQ remain open.

| Private evidence in `blackshark-v2-pro-apo-eq-pipewire-current` | SHA-256 |
| --- | --- |
| Loaded Rust shared object | `f9389523afb9107859a67501d187faac8709308f7c996af12e051a1c65971056` |
| First graph verification | `9a26512d5fa67d6b838bb62848cc8e1a0020577f6d2f91dfb3cda16b9db5d2cf` |
| Fresh graph verification | `354493bc055bb06c6908653fff603ce8742002ec2c0148dd46dae9a47501eb03` |

### Razinux workspace plug-in

`cargo build --locked --release -p razinux-audio` builds
`target/release/librazinux_audio.so`. The library also exposes a prepared
Rust filter for use by a playback backend. The LADSPA label is
`razinux_blackshark_eq`. One stereo instance reads both supplied files
before playback and keeps separate filter history for each channel.
Instantiation uses these paths from the process loading the library.

| Environment variable | File |
| --- | --- |
| `RAZINUX_EQ_REFERENCE_FILE` | Locally obtained `thx_spatial.conf.json` from the pinned 3.2.3.0 archive. The plug-in verifies the exact SHA-256 recorded above. |
| `RAZINUX_EQ_GAINS_FILE` | JSON array of 31 finite gains between −12 dB and +12 dB, in the configuration's `THIRD_OCTAVE_EQ` order. |

For a 48 kHz isolated test graph, set the filter-chain graph to the
following ports and substitute the absolute build path for the library.
The host must deliberately connect its source and capture to the graph.

```text
filter.graph = {
    nodes = [
        { type = ladspa name = eq plugin = "/absolute/build/path/librazinux_audio.so"
          label = razinux_blackshark_eq }
    ]
    inputs = [ "eq:Input L" "eq:Input R" ]
    outputs = [ "eq:Output L" "eq:Output R" ]
}
```

The workspace release build repeated the lab graph against the same
Windows input, curves and sample windows. The compared outputs matched
the corresponding prototype capture hashes. The host refused absent or
changed reference data, a 44.1 kHz stream, an incomplete curve and an
out-of-range value. An in-place stereo test also verified independent
channel history, reset and the fixed configuration snapshot. Treating
nonfinite PCM as silence is a Razinux validation policy.

| Private evidence in `blackshark-playback-eq-workspace-current` | SHA-256 |
| --- | --- |
| Workspace shared object | `f2a6b029585014d2dab934d74fbb92a0deeddb4dba57e02a77581bb87f1b2297` |
| Isolated graph verification | `3d906a8fab7c112ae346a14f95d40d3565bf20214e81e40d48cdcea5998870a8` |
| LADSPA admission and buffer check | `aa2673b8c3158f1139283fa261af49cbe04a9523d16334b076a4f38766377e1d` |

### Selecting a playback sink from the CLI

The commands below describe a build from source. The published alpha.32
preview uses the original serial-only command. [Alpha.32 CLI instructions](https://github.com/jonasthim/razinux/blob/v0.1.0-alpha.32/docs/research/blackshark-v2-pro-audio.md#selecting-a-playback-sink-from-the-cli)

Build both workspace targets to put the CLI and the plug-in next to each
other. Run `razinux audio-sinks` for the graph cookie, sink serials and
observed [USB parent associations](usb-playback-association.md). The object
ID shown by `wpctl status` is separate from the sink serial. The command
uses the selected stereo sink and preserves the session's default sink.
Run it as the desktop user from a private runtime directory.

```sh
cargo build --locked --release -p razinux -p razinux-audio
target/release/razinux audio-sinks
target/release/razinux blackshark-eq --target-serial SINK_SERIAL --target-cookie GRAPH_COOKIE \
  --reference /path/to/thx_spatial.conf.json --gains /path/to/gains.json --consent
```

The route uses WirePlumber's smart-filter policy with the observed name
and serial. Razinux checks the supplied cookie on the same core connection
that creates the two filter nodes. Admission requires WirePlumber 0.5.18
or later for its target-removal handling. The foreground process owns
the route. Stop it to restore ordinary playback selection. A new copy of
the input files is validated and sealed each time the command starts.
Concurrent starts for the same sink are refused. [WirePlumber smart filters](https://pipewire.pages.freedesktop.org/wireplumber/policies/smart_filters.html) · [WirePlumber releases](https://pipewire.pages.freedesktop.org/wireplumber/resources/releases.html)

In the isolated PipeWire 1.6.12 and WirePlumber 0.5.21 run, the selected
stream was already playing when the CLI started. Its original stream ID
and the unrelated stream stayed present. The selected stream moved
through the filter while the unrelated stream and the session default
stayed on the second dummy sink. Across two runs, the selected sink
monitor matched all 3,584 aligned Windows samples per channel for the
mixed curve when fed the measured flat output. Normal termination and
SIGKILL both restored the direct link. Removing the target removed the EQ
nodes, and WirePlumber routed the original stream according to its
ordinary policy in the original alpha.32 tests.

| Private evidence in `blackshark-playback-cli-final-current` | SHA-256 |
| --- | --- |
| Tested CLI executable | `5872c8f85778b6804abc150350f016d1f3737702542ce27896fc10fe0054472f` |
| Both selected-sink comparison receipts | `b02ff7b86bc57cf9a26ca6ebdc62e266613020290203d8fcdda06a2bb22b22c4` |
| Graph after abrupt process exit | `3064af2092b16b2503b7466a0613e0889e2ec775439bed11cdc3728dfa480f5a` |
| Graph after target removal | `a932cfb65081aa4352f160ceca67079c35db8e380ac234dc1dddb0f7d8e12c7c` |

The graph-bound source build repeated the stereo comparison with zero
peak error and restored the direct links after normal stop and SIGKILL.
It reported route removal and exited when the selected sink disappeared.
A socket activation test restarted PipeWire while retaining the listener
inode. The same sink serial reappeared with a different core cookie. The
worker rejected the old cookie, and the replacement core received no EQ
nodes. These were isolated PipeWire 1.6.12 and WirePlumber 0.5.21 runs.
The same route and sink-removal checks passed in a locally repacked
alpha.32 AppImage using extract-and-run mode with the updated CLI.

| Private evidence in `graph-bound-eq-current` | SHA-256 |
| --- | --- |
| Graph-bound route, comparison and sink removal | `1f1792b0338044b071e59b8cd2feebd7c69b7592a27bf26784c8c196855afd63` |
| Activated listener restart and stale cookie rejection | `35d0a2e2bfd1fe96bae349205ddd39cc63efdcf1032035ed3d751141497e257f` |

The transcript in `graph-bound-eq-appimage-current` has SHA-256
`ee1e86b3912eb6246ef01acd1d66c5f33ae5a6e3e2896e41051d5e6d7e21447f`.

The alpha.32 packaging includes the Rust plug-in beside the portable
payload and under the private application library directory in Debian,
Arch, RPM and AppImage builds. The portable installer stages the same
library in the selected prefix. The binary AUR recipe imports the exact
Arch payload. Device Audio controls, physical headset output and
target-desktop acceptance remain open.

### Running the equaliser through the resident

With the desktop user's Razinux session service running, the source build
can keep one equaliser route active after its requesting CLI exits. Select a
current stereo sink with `razinux audio-sinks`. Supply the graph cookie, sink
serial, local driver reference configuration and 31-band gains file as in the
foreground command.

```sh
razinux blackshark-eq resident start --target-serial SINK_SERIAL --target-cookie GRAPH_COOKIE \
  --reference /path/to/thx_spatial.conf.json --gains /path/to/gains.json --consent
razinux blackshark-eq resident status
razinux blackshark-eq resident stop JOB_ID
```

The start reply gives the job ID and the target. Status shows when the
PipeWire filter loads or the worker exits. The resident refuses a second
start while one route is active. Stop requires the matching job ID.
Stopping the resident also removes the route. An idle-restart request
fails while an equaliser worker is active, so package maintenance cannot
silently take the route away.

The development CLI reads and validates the gain array before requesting
the route. It sends the 31 values to the resident, which passes them to
the worker in a sealed anonymous file. Editing or removing the original
gains file after submission has no effect on the queued curve. The worker
still verifies the locally supplied driver reference and builds the
filter before it changes the playback route.

A separate session client submitted an inline curve to the source-built
resident with no gains file present. On an isolated 48 kHz stereo
PipeWire graph the route reproduced all 3,584 aligned Windows reference
samples per channel. The later CLI starts using a gains file also
loaded. The unrelated sink retained its stream, and stopping the route
restored direct playback. The private receipt in
`resident-eq-inline-gains-Gc02bY` has SHA-256
`7e5faee796bac12f1659eeca7de15a4aac137f4643014a054e40162c6f4410db`.

When a protocol 22 client encounters the protocol 21 resident from alpha.35,
it asks that resident to retire only if the expected workspace and instance
still match and the resident is idle. The resident refuses if it still owns an
equaliser route, even after the route's original client has exited. An isolated
PipeWire trial used the accepted alpha.35 AppImage and the protocol 22 client.
It verified that the busy refusal preserved the worker and selected route.
A later instance accepted retirement after sink loss stopped its route. The
private receipt in `eq-upgrade-active-route.wrPlJ3` has SHA-256
`42dc6db6633269d838209df3cdd91f33b6460c70de0c74f6fa0f2b023094ede1`.

The source-built CLI and the published AppRun layout with source-built
binaries each passed on private PipeWire graphs. The resident refused a
stale graph cookie, duplicate start and stop with the wrong job ID. Stopping
the filter, stopping the resident and killing the resident restored direct
playback. Removing the selected sink retired the route while the unrelated
sink kept its original stream. In both paths, the 3,584 aligned Windows
samples per channel matched bit for bit at 48 kHz. The foreground CLI
repeated the same output comparison separately. Desktop controls, release
package verification for the resident path and physical headset output
remain open.

| Private evidence in `resident-equalizer-route-current` | SHA-256 |
| --- | --- |
| Native resident | `3536fe408fee71d3e54e3cb06c0488de37c0b352d4b322ccb2d82d84ab18cb24` |
| Extracted AppRun layout | `febff5ed6f66e9d87ac53d40f61d2fa27e16e5feceda7953608ef884bb486b2b` |
| Foreground sample comparison | `2b2a7515c0e1c1d4686e2ca852910cb7702b52ac6e9c25b78fb1d76c896e5676` |

## BlackShark V2 Pro (2023) package comparison

The pinned Synapse 1365 manifest, build 2611120908, supplies APO installer
3.2.3.0 with SHA-256
`8fb66381e7548f5c6dcdea16adb7289e8c368354f03b4074e83e8fc2f3b37d07`.
The 2023 USB INF binds `1532:0555` interface 0. Its `thx_spatial.conf.json`
is byte-identical to the 2020 file. The 2023 playback DLL SHA-256 is
`fc2bb0bcee9332872a0e9da17e65fc2d1d30be5e7064cef8140a5786c3f9063c`.
The playback and microphone DLL pairs have identical PE sections.
Removing the checksum and certificate data and clearing the certificate
directory entry yields identical file bytes in each pair.
REA 6.7.0 and Ghidra 12.1.4 independently inspected the 2023 playback
stream `APOProcess` at `0x1805059f0` under evidence ID
`ev_48aab9d33f929bebf1e31dde8ef33c880df3deea575476326f166f70b2c0e24e`.
[Razer 2023 middleware manifest](https://apps.razer.com/synapse/products/1365/mw/manifest.json)

In the USB-free Windows lab, the only files changed from the earlier
comparison were the two pinned DLLs. Flat, mixed and high EQ runs each
submitted 4,096 stereo frames at 48 kHz. Both packages returned identical
stream and mode samples throughout. Their APO-reported latency was
10.6666 ms. On an isolated Linux graph, the accepted alpha.32 portable
plug-in using the 2023 configuration matched all 3,584 aligned
mixed-EQ samples per channel from the 2023 Windows run. The two monitor
links were verified by channel before and after the assay.

The comparison covers a shared playback EQ path on the virtual endpoint.
Physical output, microphone processing, preset behaviour, other rates and
desktop Audio controls require separate acceptance.

| Private comparison evidence | SHA-256 |
| --- | --- |
| PE image comparison | `e168be53588c813a9ba92193f8c086ef7f3c65b1cec8cfb588f719993f99f85d` |
| Windows 2023 receipt | `45c1f9944d9947b2ed48bf03d45d5ec6e408684d17115d0ad74b004ddf60a49d` |
| Windows output comparison | `51105d4e31d1fdb3c2b094597b2031656115f1cc4c90c136448e79c91611fe92` |
| Linux capture receipt | `afaa5940b26b159fd458df3a4e73d1c603641049b6e5e2dfd8d6d70e21e6065f` |

## Output acceptance

A reference capture still needs the actual endpoint, loaded component and
service identity, selected processing mode, complete settings and negotiated
media format. Capture bypass and processed output from the same input at
recorded gain and routing, with frame timing and repeatability. Compare
against an independent Rust/Linux implementation on an observed Linux audio
interface. [DSP acceptance requirements](validation-evidence.md#audio-and-dsp-equivalence)
