# Naga Pro reference identity and recovered contracts

Reference acquired from the installed Synapse navigation and its application logs on 2026-12-08. Vendor bytes remain private analysis inputs; none are product source or assets.

## Frontend and middleware are separate artifacts

| Artifact | Official route | Pinned identity |
| --- | --- | --- |
| Naga UI | `https://apps.razer.com/synapse/products/143/ui/` | Version 1.0.0, build 2610141010, commit `5d27d3b8d127685f0056a4ad06f6c182d636b6fb` |
| Naga middleware | `https://apps.razer.com/synapse/products/143/mw/` | Version 1.0.0, build 2611161215, commit `8ce8f7d32283aa17140ca531a0e2764abd09008c` |
| UI main | `static/js/main.060d6222.js` | SHA-256 `2e67bfb6a55b63fb9cf2cab9a3f9243f08d1dd6e699630e081039eb8b6f610aa` |

The UI acquisition retained 59 HTML/manifest/JavaScript/CSS artifacts, 7,619,969 bytes, with no acquisition errors. Source maps were outside the selected acquisition scope. Middleware uses a different bundler layout: `asset-manifest.json` returned 404; its HTML, runtime-observed chunk and service-worker precache supplied the actual source names. Each acquisition has a per-file URL, SHA-256 and HTTP metadata record. Later added chunks are outside an earlier REA record's inventory identity.

REA CLI 6.7.0 records:

- UI main and onboard-memory menu: `ev_71f2df67a219ea2450f12f44b775d7279c6bb8f8a90d8423ccd9bd5beabfb14c` (`naga-pro-ui-contracts.json`). Fifty inventoried files were outside its selected analysis.
- Middleware main and `7846.f61ac09d901526264e32.js`: `ev_ef8c01a3c421caf3c2620d5b72df53b8283c1ad9fc146600b2001f82a93d9ea8` (`naga-pro-middleware-contracts.json`). Additional lazily loaded chunks require their own analysis.
- Dashboard assignment utilities: `ev_6de9441f73c3e38db003e7959d05f1bdfa099b13767c25e463b993c25cbfb6d6`.

These are inert static analyses. Zero Electron declarations in browser bundles do not imply absence of an App Engine backend. Semantic limits and unresolved imports remain in the full records.

## Model metadata and defaults

UI webpack module 99171 exports `DeviceInfo`, `DEFAULTPROFILE`, `POLLING_RATE`, `QUICK_EFFECTS` and firmware report IDs. Local AST binding projections retain exact source ranges and hashes; they corroborate the REA input and are not separate REA evidence IDs.

- Vendor 5426 (`1532`), product 143 (`008f`), dongle 144 (`0090`). Middleware also declares BLE ID 146 (`0092`) and control interface 0. A receiver entry alone does not establish a connected child or verified feature support.
- DPI range 100–20000, step 50, independent X/Y capability declared.
- Five default stages: 400, 800, 1600, 3200, 6400 on both axes; stage 3 active, stages enabled.
- Polling choices 125, 500, 1000 Hz; default 1000. Middleware defaults include separate wireless polling state.
- Default brightness enabled at 33; display-off and idle-off disabled, idle duration 1 minute.
- The UI default object declares power-saving 5 minutes and low-power threshold 5%. The live reference showed idle sleep 1 minute. Defaults must not be mistaken for observed hardware state.
- Four onboard slots; declared onboard brightness/DPI/polling and assignment capabilities do not prove their implementation or hardware acceptance.
- Report IDs 4 (key report) and 5 (hardware event).
- The UI and middleware differ in details (including BLE metadata and side-panel status handling); preserve those differences until their runtime roles are traced.

## Native reference snapshot

The Windows-installed Common components and PID008f/PID0092 driver directories were copied into a task-specific guest archive. Archive SHA-256: `856898a64f5f3ffdfeae580f6dd424a4d0559ac7f61eb69a02063ddea756abbf`. All 57 regular files matched the guest-generated size/SHA-256 manifest after path normalization.

`RzDev_008f.sys` SHA-256: `6c88125e071a2964680efc333ee6d239951bd9e3cb64123941d5af7fcefccaa3`. REA artifact inspection: `ev_44f2bd97c7e97aed648affff817b8dc58104ccd2daf1b50a52cdc8e1beb0dadf`; GNU objdump header evidence: `ev_1c4c4d3c9aeea3239da944c549d17b4866309801dd9ab33002c68b5b74057552`. Metadata inspection is not a reconstruction of driver behavior. Native control-flow analysis remains pending where needed.

## Physical scope

Only `1532:0090` was transferred temporarily to the existing Windows VM. Device pages, available controls and current displayed values were captured. No assignment was saved, no calibration or pairing operation was run, and no firmware was flashed. No physical USB transaction trace was captured. Firmware identity and packet-level hardware comparisons remain open requirements.

[Connection identity](naga-connection-identity.md) records how Synapse groups
the cable and receiver and compares its grouping inputs with the Linux reads.
