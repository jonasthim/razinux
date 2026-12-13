# Synapse 4 profile files

`razinux inspect-synapse4 PATH` reads a `.synapse4` file and prints its product,
category, profiles and macros as JSON. It reports the checksum result per
record and retains duplicate macro records. The command leaves the workspace
and devices untouched. Converting the settings into Razinux profiles and
integrating the desktop import dialog are separate steps.

## Recovered file contract

REA 6.7.0 inspected the pinned Naga Pro product 143 middleware build
2611161215 and the Profiles frontend build 2610141116. Ranges below use
UTF-16 offsets with an exclusive end.

| Artifact and SHA-256 | Function and evidence |
| --- | --- |
| Naga middleware chunk `7846.f61ac09d901526264e32.js`, `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1` | Module 30525 export task [621503,623175) and checksum helper [294653,294761). Evidence `ev_c7f9567fc5694e01a869281d4c42a3cd4ada81d4f5a4ab4c0229500da66e8e75`. |
| Profiles chunk `6360.49064bb7.chunk.js`, `3e37bbe65b293441793ac411e3c16fb68f98e60909e8fd1eeab52d17f28d1dc1` | Module 16906 file reader and per-record decoder [180785,181823). Evidence `ev_a5db4af29ec865561e4a857959601cb642b92ec89928c0be781f13ac88f448a8`. |
| Profiles `main.bceb4af9.js`, `decf7f8cd89446aab51c80fefb5c3053ae056285a0673692c58bc459a4027837` | Module 31867 exports its checksum helper [734114,734213). The same Profiles evidence covers this asset. |

The writer submits UTF-8 JSON with a product ID, device name, category and
arrays of profile and macro records to the save dialog. Each record contains
a display name, a Base64-encoded JSON payload and an MD5 checksum. The
checksum uses sorted object keys, ECMAScript number formatting and the
original array order. It excludes top-level `hash` and `gamemode` from the
payload. The displayed name outside the payload can change independently of
the checksum. Naga's writer also escapes the less-than character in the
checksum input. The pinned Profiles importer uses the plain form.

## Reference replay and Linux validation

Isolated Chromium 159.0.8154.58 ran the selected writer, importer and hash
factories. The harness supplied two synthetic Naga profile records, a shared
macro, a UTF-8 Base64 bridge at the writer's Buffer boundary and a recording
save dialog. It loaded the emitted file with the importer. The writer left
out the derived `appEngine` field and emitted two identical macro records.
The importer decoded the ordinary Unicode profile and its two macro records.
It rejected the profile containing `<` with a checksum warning. Changing
the display name in the envelope worked, while replacing the payload lost
the checksum match. The importer admitted a same-category device with a
different product ID and raised a warning. A different category and product
admitted no profiles in the tested case.

The Rust CLI decoded both measured checksum forms in the writer's output and
kept the duplicate macro records. Tests include non-ASCII object keys,
numeric property names, fractional and exponent values, a changed payload,
and a malformed macro record. The 16 MiB file limit, regular-file check and
per-record rejection labels are Razinux validation policy. MD5 here identifies
the vendor file checksum. The parser uses RustCrypto `md-5`, `ryu-js` for
ECMAScript number formatting, and the workspace's existing `base64` package
to decode the payload.

| Evidence | SHA-256 |
| --- | --- |
| Private renderer receipt in `vendor-profile-file-reference.NYbCFp` | `cbd7b03f0fbef098695504627bff7c97566c88934c2a2ea464345a4ce353cb6e` |
| [Fixture with authored input records](../../crates/razinux/tests/fixtures/naga-profile-reference.synapse4) | `36a8d07cd0a38692d71e1e7ae5016f8d179c812cf8de54e1d131c83045068fe3` |
| Source-build CLI JSON output in the private evidence directory | `fc7b5b5447d6f4f0c3bfa0d56b4999271fbf1d29e3c40c3a6025e7f1295265a7` |

The isolated replay used the retained assets and did not verify which
chunks the installed Synapse UI loads. The live save dialog, typed settings
migration, desktop import and other Synapse file formats remain open.
[Razer Synapse 3 and 4 profile FAQ](https://mysupport.razer.com/app/answers/detail/a_id/13814/)
