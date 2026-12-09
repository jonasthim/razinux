# Explicit saved macro key identity

Task12 continuation under the approved full Synapse reconstruction design.
Previous accepted Linux capture transport is3a8bfcd; its exact CI48410333112
is live and must be followed without restarting. Full Task12 BASE552d894d79dd2cbebb0b01d11d4dc0fe2003a97e remains open.

The measured native recorder distinguishes main/keypad Enter using raw flags;
Linux supplies different EV_KEY codes28/96. Windows scan, VK, recorder flags,
compiled flags, HID usage and Linux codes are not interchangeable. Current
macro string labels cannot retain source namespace or distinguish logical
fallbacks and aggregate modifiers. This step repairs the saved intent before
resident input integration; it does not invent vendor scan conversions.

Implement MacroKey with explicit LinuxEvdev(u16), DesktopPhysical(String),
DesktopLogical(String) and DesktopModifier(ModifierKey) identities. Linux codes
validate against inspected non-reserved KEY_MAX. Desktop labels remain bounded,
uninterpreted focused-window identities with the toolkit's known loss of some
native distinctions. Generic modifiers do not acquire a left/right identity.
Serde tags the namespace and rejects plain legacy strings and unknown fields.
No implicit string-to-physical-key conversions. Recorder/player held state and
workspace limits compare the complete identity.

Update focused recorder to use physical only when the event actually supplies
it, logical otherwise; modifier reconciliation uses the generic modifier type.
The step editor must retain and visibly choose the identity namespace when
opening/saving existing steps; Linux codes stay numeric and are never parsed
from an ambiguous KeyA label. Authored demonstration fixtures explicitly state
their desktop-physical provenance. No physical input or output is activated.

Increment private workspace document/database schema to3. Preserve unsupported
schema files; do not migrate or silently reset. Update ordinary fixtures and
versioned upgrade acceptance to distinguish supported data persistence from
unsupported old-format preservation. No backward adapters before1.0. Describe
the source-only format change without relabelling released alpha8 assets.

RED→GREEN core identity validation/serde/recorder ownership, service exact
workspace roundtrip/unsupported preservation and GUI source/form roundtrips.
Run all locked workspace checks, explicit isolated native GUI recording/editor
checks and no-hardware package gates as appropriate. Tests never open host
input/USB/uinput or modify host policy. One fresh whole-milestone review, one
bounded correction pass, then commit/push and observe exact-source CI. Keep all
global recording/execution, physical control and vendor parity requirements open.

Local implementation checks:533workspace tests/0failed/1ignored, strictClippy,
lockedbuild, explicitnativeCLI/storage tests and private native smoke passed.
The realalpha8 portable GUI produced schema2; currentactual service refused it
without a byte change. A separate fresh schema3 GUI restart retained the exact
file/taggedkeys. SIGTERM is explicitly distinguished from gracefulwindowclose.
Final validator retains rawCLI/status outputs and before/after fingerprints.
Versioned RPM execution waits for a newversioned candidate; source-runtime
acceptance is not relabelled package-upgrade acceptance. One fresh review and
exact-source CI remain outstanding. Full Task12/1.0 remains open.

One fresh review completed; the one bounded correction pass fixes positional
key decoding, enum-object modifier codes, mixed service/status failure acceptance,
missing fresh persistent RPM checkpoints and Python bytecode pollution. Each had
an observed RED→GREEN check. All535workspace tests/0failed/1ignored in101groups,
strictClippy/fmt/lockedbuild/diffcheck and4explicitnativeGUI checks pass afterward.
Post-review actual binary runtime session1796853952261 verifies exact schema2
refusal/endpointabsence, byte-identical old database and fresh schema3 restart
with byte-identical saved data; no owned residents remain. No second review.
One minor remains deferred: the future Fedora job's raw refusal JSON is not
exported out of its disposable container. Versioned candidate acceptance still
awaits a distinct package version. Exact-source CI remains required after push.
