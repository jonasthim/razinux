# Evidence required for vendor behavior

Resolve Razer behavior from the available current application/drivers with REA
and direct runtime observation before implementing it. Validate the Rust/Linux
result separately. These are requirements for continuing the approved full
Synapse scope, not a claim that the remaining features already pass.

## Record the decision and its support

For each behavior, retain the artifact origin, version or missing-version fact,
SHA-256, exact function/source range and canonical REA evidence ID. Link the
implementation decision to its runtime inputs, state, outputs and failure paths.
Identify both what the evidence establishes and what remains unresolved.

| Classification | Meaning |
| --- | --- |
| Recovered code | A pinned static branch, format or function. It does not prove execution or current UI loading. |
| Measured reference behavior | Direct observations from identified reference processes/devices, with raw results and independently checked outcomes. |
| Measured Rust/Linux behavior | Tests or observations of the Rust implementation and actual Linux interfaces, with their own environment and limits. |
| Project policy | A deliberate validation, ownership, scheduling or persistence choice. Keep it distinct from recovered vendor behavior. |
| Unverified assumption | A hypothesis awaiting evidence. It cannot fill a vendor compatibility gap or justify an enabled physical control. |

A current executable/ASAR hash does not establish that a separately downloaded
frontend asset is loaded. A module file hash does not establish every byte of
loaded memory. Record those identities separately. Preserve disagreements and
failed experiments; do not replace them with a passing fixture.

Inspect actual Linux interfaces before inventing their fixtures. Label inert
fault tests and authored examples. Unit tests can verify our code against a
chosen contract; they do not prove that the contract describes Razer behavior.

## Hardware and firmware acceptance

Name the exact model, firmware, transport, interface/selectors, capability and
operation tested. Compare requested state, transport acknowledgement, observed
readback, physical effect and persistence where applicable. A completed transfer,
enumerated PID or stored preference is insufficient. Verify failure, cancellation,
disconnect and recovery behavior at the boundary the feature uses.

Keep software-reference, Linux integration and physical-device observations
separate. A virtual guest observation is useful evidence of that guest boundary;
it is not a physical device or compositor-delivery result. Broader models,
firmware and transports remain unverified until their own evidence supports them.

## Audio and DSP equivalence

First identify which processing occurs in hardware, firmware, a host DSP module
or another service. Pin the actual Razer modules/drivers and trace the relevant
parameter/control and processing paths. Similar control names or a conventional
filter implementation do not establish that Razer uses the same algorithm.

For each comparison retain:

- The reference module/device/firmware versions and hashes, loaded processing
  path, enabled/bypass state and complete feature settings.
- Input-signal identity and hash, generation parameters or licensed provenance,
  negotiated sample format/rate, channel mapping, routing, gain and other active
  processing. Inspect the actual Linux audio interface before defining fixtures.
- Raw reference and Rust/Linux output hashes, capture method, clock behavior,
  latency and repeatability. Document alignment, resampling, drift correction or
  normalisation; do not silently remove the difference being measured.
- Feature-appropriate metrics and tolerances chosen from the recovered contract,
  measured reference variability and intended behavior before judging the Rust
  result. Record units and per-channel results; retain failures.

Use known signals suited to the feature: for example impulses/sweeps for a
linear filter, level steps for dynamics, and controlled content for nonlinear,
adaptive or speech processing. Silence and bypass comparisons help identify
unintended processing. These are comparison methods, not recovered Razer
algorithms or an assertion that any particular signal set proves equivalence.

Repeat on the real Linux processing path and hardware where the feature depends
on them. Parameter roundtrips and synthetic DSP unit tests remain separate from
output equivalence, latency and physical acceptance. No Razer DSP-equivalence
claim is currently established by this project.

## Scope and reporting

Update the [implementation evidence index](implementation-evidence.md),
[compatibility ledger](../parity.md) and [development status](../progress.md)
with the same boundaries. Unknown behavior stays unfinished while research and
capture preparation continue. Full 1.0 acceptance requires the approved feature
scope; passing one layer does not complete another.

Use Razer reference artifacts only. Never consult OpenRazer or substitute
Logitech protocol/DSP code. Sharing a Ghidra setup does not share vendor behavior.
