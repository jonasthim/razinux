# Observed USB connections backend plan

Spec: `docs/superpowers/specs/2026-12-10-observed-usb-connections-design.md`.

1. Freeze exact core association/grouped-view and service read-only resolver declarations; notify Home owner. No GUI view implementation in this lane.
2. TDD core association validation/grouping using distinct same-model parents, mixed/unresolved transports, inconsistent parent/handle data and bounds. Update required endpoint constructor fields mechanically.
3. TDD production platform parser on private fixtures matching measured USB device/interface/HID ancestry, product labels, multiple mice and unresolved/malformed/changed metadata. Preserve metadata-only behaviour.
4. Map platform observations in CLI worker; required association traverses bounded document2 worker transfer and session9 inventory. Test codec and real/private worker/service paths.
5. TDD service handle continuity, unavailable refusal, successful absence/replacement expiry and read-only resolution. No arbitrary TTL or actuation RPC.
6. Run focused core/platform/CLI/service tests and strict scoped Clippy/format checks, coordinating Cargo with Home owner. Root owns version/manifest/notes and final whole-workspace verification. Retain RED/GREEN evidence in main `.analysis/evidence/observed-usb-connections-current/`; no commit/push/release or host/hardware actions.

Root integration: formatting, strict workspace Clippy, all 790 tests (two ignored)
and the locked workspace build passed. Independent integration review found no
actionable issue. This establishes source integration, not physical settings or
release acceptance. The source remains in development for alpha.13.

Live metadata acceptance: the actual source-built ordinary-user worker returned
two USB parents, eight HID endpoints and zero unresolved associations. All fields
matched direct sysfs snapshots before and after capture. Only InventoryBegin and
InventoryRead were sent; the worker exited 0 and was reaped normally. Evidence
is retained under `observed-usb-connections-current/live-metadata/`.
