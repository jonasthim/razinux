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
- `0x4025fd..0x4026b0` sequences setup helpers and cleanup. Extraction, launch and
  argument helpers remain unexpanded. Evidence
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
