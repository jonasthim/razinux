# Available App Engine installer boundary

This is static preparation for an owned reference lab, separate from Razinux
packaging and installer behavior. No Razer installer was executed in this pass.

The cached `RazerAppEngineSetup-v4.0.896.exe` is227,232,264 bytes, SHA-256
`a8314ba4ef6124a0a5f6af32654bced378e90b28662cdd198c07fac05ef6bac7`.
Its PE32 launcher identifies Setup Factory and reports file/product version
4.0.896.0. Those metadata are distinct from the installed App Engine product
version4.0.896.29 in the [reference identity index](implementation-evidence.md).

Two independently decoded embedded ZIP ranges contain171 and3 members. CRC-read
AppEngine and mapping DLL payloads exactly match the pinned installed-reference
SHA-256 identities and existing extracted bytes. This establishes payload
identity. The remaining49,312,605-byte tail includes opaque installer material
and certificate data; decoded ZIP coverage is not complete installation coverage.

REA6.7.0 with Ghidra12.1.4 recovered two launcher functions:

- `0x401df8..0x402157` prepares a temporary directory and paths for `irsetup.exe`
  and `lua5.3.dll`, including free-space/error handling. Evidence
  `ev_c4f05044d26de8934f4718f04825208125226a3a29ac236f6631e99bc7e0f278`.
- `0x4025fd..0x4026b0` sequences setup helpers and cleanup. This first pass left
  extraction, launch and argument helpers unexpanded. Evidence
  `ev_d4afa70ed92224333401c6b7d74f162a5cfd6b1f171cc1ad1cd4d13097097e04`.

Root independently reconciled all34 retained evidence files, full source bytes,
PE mappings/body ranges and both key ZIP payloads. Complete canonical dossier
records and bounded projections remain private in
`installer-reference-prep/session-1796884811609337222`.

Silent flags, offline installation success, launch suppression, final directory,
elevation, service/driver registration and network effects remain unverified.
The embedded Setup Factory script/runtime and helper behavior need further
recovery and owned runtime observation. Local payload availability does not prove
portable readiness or Synapse module/cache completeness. No Rust vendor behavior
is inferred from these static results.

Provider close and supervisor exit0 were observed. The supervisor and temporary
Ghidra project are absent. Child REA/Ghidra PIDs were not retained, so complete
subprocess reaping cannot be proven. A separately sealed cleanup scan found no
exact session/project matches; it cannot exclude an orphan lacking those tokens.
No VM, device, host policy/package or physical setting operation occurred.

## Child handoff follow-up

Two later dossiers on the same source resolve `0x402158..0x4025fc` and
`0x4016fb..0x4018bf`. The first constructs internal child arguments and calls
`ShellExecuteExW` on the temporary `irsetup.exe`. An input flag controls waiting;
its setter/parser remains unknown. The nonwaiting branch maps status0x103 to0.
Windows defines259 as `STILL_ACTIVE` before process termination, so launcher
exit0 alone cannot establish completed installation.
[Microsoft process-status contract](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getexitcodeprocess)

The preceding phase reads a size and writes a Lua DLL to the previously traced
temporary path. That pass left the preceding extractor `0x401590` unexpanded;
the next bounded trace below resolves its body. Child scripts, public argument parsing and installation effects
remain unresolved; neither function is an offline-installation result.

Evidence IDs:
`ev_57cfbb59e071297f8dd50c9933617f3c630ee94245571a126052e3000a22493c`
and `ev_1974f2eea20d0ded5443f4595901151a7461b58e45bc63ca08da6c74c4a8bb7b`.
Root reconciled all26 sealed files, both source ranges,65 call encodings/import
mappings and15 source literal ranges in private
`installer-handoff-followup/session-1796885684598708217`. Close, direct REA-child
exit0 and terminal exit0 are retained. All102 sampled process identities and the
temporary project are absent. Sampling can miss fast descendants; observed
absence is not independent proof of grandchild reaping. No vendor/VM execution
or Rust behavior change occurred in this follow-up.

## Extractor follow-up

REA next recovered `0x401590..0x4016fa`, evidence
`ev_c8551fefa9f2a951cdb6ac7008693dbe7830be59211725bdcbc1a65078ba0500`.
It reads a state-supplied child size/offset, XORs the first minimum(size,2000)
bytes with7, writes the temporary child and advances the source offset.
Applying that exact transform at a separately selected source candidate yields
a PE32 header with UPX0/UPX1/resource sections; adjacent bytes fit the subsequent
Lua-file phase. At that checkpoint initializer `0x401abb` was unrecovered; these
candidate offsets were not established runtime assignments. The derived partial header is
not a validated executable child or installer script.

Root reconciled31 sealed files, the source function range,13 call encodings,
two literal ranges and the derived-header consistency in private
`installer-extractor-followup/session-1796887430969727183`. Provider closure,
direct-child/terminal exit0 and absence of104 sampled original process identities
are retained, with the same sampling/grandchild-reaping limits. No vendor or VM
execution, public installer option or Rust behavior follows from this pass.

## Recovered initializer

The same pinned artifact now has a recovered initializer at
`0x401abb..0x401df7` (829 bytes), REA evidence
`ev_8a43019dc6a48d3aadf5089d515bcd22e8c7919630b7fa6887d30a01a5ed8b65`.
It opens the state-supplied path, scans from32000 in128000-byte blocks while the
block base is below10MiB, and searches for the16-byte `e0e0..e7e7` marker. On
successful reads it consumes a one-byte segment flag, one-byte compression
indicator, eight-byte total and eight-byte engine size. This does not establish
the compression algorithm or a public installer option.

Applying that parser conditionally to the exact pinned file finds the marker at
1799168, flags0/1, declared total227220254 and engine size1856744. The resulting
cursor1799202 and extent ending3655946 agree with the prior extraction candidate.
This ties the offsets to recovered code conditional on opening this artifact and
successful I/O; no actual runtime assignment or installation is observed.

Root independently reconciled all45 sealed files, original PE address mapping,
829 function bytes,253 instruction encodings,23 call encodings, seven UTF16
literals and the header reconstruction. Two register-call targets remain
unresolved. Private evidence is retained under
`installer-initializer-recovery/session-1796897880467167455`.
The provider closed and its children were reaped; two adopted children exited
with signal9, whose sender/cause is unproved. No vendor/child execution, Windows
VM mutation or Rust vendor behavior follows from this static result.
