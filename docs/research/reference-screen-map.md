# Observed Synapse reference screens

Observed 2026-12-08 in the existing Windows 11 VM. App Engine/Synapse installer bundle: 4.0.896; dashboard: 4.0.86.2610281118. Device pages have independent builds. These observations establish exposed controls and state, not implemented Rust behavior or hardware conformance.

| Screen | Observed structure and behavior | Pending comparison |
| --- | --- | --- |
| Dashboard | Black application tab bar; dark navigation and content; device installation opens a separate device tab | All dashboard actions, modules, errors and onboarding |
| Macro, empty | Macro selector, New Macro, My Macros/Key Binds tabs; recording toolbar; delay, keyboard, mouse, nested macro, launch, command, text and loop actions; AI template actions appeared after initialization | Creation, recording, editing, export, execution and cancellation |
| Linked Games | Games/Devices tabs, add/search controls, view filter, ordering, application tiles and add/drop tile | Application matching, links and switching |
| Naga installation | Device component installation progress; listed sensor calibration, Hypershift and Chroma features; then device pages became available | Failure, retry, offline and upgrade paths |
| Naga Customize | Profile selector/menu, onboard memory popup, top/2/6/12 button diagrams, Standard/Hypershift view, pairing utility link | Every assignment category, side-panel detection, reset and save semantics |
| Naga assignment editor | Floating panel opened from side button 1; Default category and Save/Cancel; Inter-Device requires multiple devices; Switch Chroma Effect requires Chroma Studio | Every category and validation; inspected editors were closed without saving |
| Naga Performance | Five stages: 400/800/1600/3200/6400, stage 3 active; range 100–20000 DPI; 125/500/1000 Hz choices; Windows mouse properties link | Changes, independent X/Y controls, software/onboard application and observed readback |
| Naga Lighting | Brightness 0–100; observed 33; display-off and idle-off controls; idle range 1–15 min; Quick/Advanced Effects | Every effect parameter and actual output; advanced companion workflow |
| Naga quick-effect list | Audio Meter, Breathing, Reactive, Spectrum Cycling, Static, Tidal; Spectrum Cycling selected | Effect IDs, payloads, timing and synchronization |
| Naga Power | Idle sleep 1–15 min, observed 1; low-power threshold 5–100%, observed 5; battery indicator displayed 100% | Power events and actual battery/idle behavior |
| Naga Calibration | Smart Tracking/Manual Calibration; asymmetric cutoff checkbox; Low/Medium/High tracking distance, Medium selected | Manual flow, calibration tables and sensor measurements; calibration was not run |
| Naga onboard memory | Current profile plus four selectable slots with red/green/blue/cyan indicators; available-memory display | Slot assignment, persistence, limits and recovery; no slot was changed |

Screenshots remain private under the original checkout's `.analysis/windows-naga-*.png`. Their hashes and scope are retained in `.analysis/evidence/naga-screen-captures.json`. Firmware version was not established by this inspection.

The approved temporary transfer completed normally. The mouse returned with the same USB identity, Linux `usbhid` binding and VirtualBox Available state; the access helper exited and removed its temporary ACL entries. The reference identifies product 143 (`008f`) and dongle 144 (`0090`), so the observed `1532:0090` entry must not be described as proof of a direct wired mouse connection.
