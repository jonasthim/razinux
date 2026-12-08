# Synapse 4 initial discovery — 2026-12-08

The user requests a complete open-source Rust recreation driven by REA, excludes OpenRazer as a reference, and authorizes installation in the existing Windows VM.

## Retained artifact

Official product page: https://www.razer.com/eu-en/synapse-4
Download: https://rzr.to/synapse-4-pc-download
Local: .analysis/vendor/RazerSynapseInstaller.exe
Size: 14,923,464 bytes
SHA-256: e4eabf1a0cf030b773a1a14ed22f4cb337c5f85638863260215b6315d83eb570

REA CLI: 6.7.0, installed at /home/thim/.npm/_npx/9b9809298fe40d2c/node_modules/rea-agents/scripts/rea.mjs.

## Evidence

- installer-artifact.json: ev_e61041d8998388368ba3310d0ec7e4c384c99b1c18aff2ee2f0331939962f9c3. PE artifact inventory; no child container entries in this generic provider. This does not prove embedded resources are absent.
- installer-resources.json: ev_82307743f0cd0939025d14e5ec353ec2074316c9bf5d645eb4380cecc89feb70. Static PE resource map.
- installer-core-managed.json: ev_4db13f0992088300abc608c2a29300909ed0ca36931dbca34ed91b30aeaab6f6. Razer.Installer.Core.dll, SHA-256 bdcb81a0545abdf60de7cf385bb3192b3972c9831d2de7ec50ec3655a3d29b12, x86 CIL, .NETStandard v2.0 target framework.
- installer-core-members.json: ev_9d0cd4def3ec53d6be024158cdb64f9d0784aa5c5386a064f91316ec01dbf67a. Managed types, signatures, CIL references, literal strings, and explicit coverage/limitations.

Evidence files are retained in .analysis/evidence. They are complete CLI JSON records, not an exported multi-record Evidence bundle. Parse selected JSON fields rather than printing their one-line contents.

## Static extraction

7z lists and extracts 81 flat files from the nested PE/DotNetZip payload without executing vendor code. Installer version metadata reports 2.6.0.890. This is the installer version, not a confirmed Synapse build.

InstallerConfiguration.xml names discovery3.razerapi.com, endpoint prod, and manifest3.razerapi.com. REA literal tokens 0x700000a3, 0x700000e5, 0x70000115, 0x700001f3 and 0x70000205 anchor discovery base, endpoint path format, manifest base, tag format and prod. ManifestDownloader and endpoint model types are present. No successful live package request has yet been established.

## Host and reference VM

USB sysfs enumerates Razer Naga Pro, 1532:0090. This is discovery evidence only.
VirtualBox VM windows 11, UUID 0f5ecf66-f6e7-4773-b5be-1a3684c0c16f, is running. Guest Additions 7.2.22, logged-in account thim, existing GHub-reference-ready snapshot. Preserve the existing guest and reference work. VM installation of Synapse is explicitly authorized; no mouse passthrough has been requested or performed.

## Next discovery

Install the official reference, establish the exact Synapse build, acquire immutable installed-package copies, and trace the full screen/feature/service inventory with REA. Static names and strings alone do not prove feature behavior.
