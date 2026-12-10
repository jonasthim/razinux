# Native GUI selected-source recording

Implements one real-backend capability from the approved full reconstruction
design and Handoff task12. Continuous implementation is already authorised.

The native desktop's Record action opens a shared themed modal. It lists the
resident service's observed input sources, requires a deliberate source choice
and unchecked global-input consent, and explains idle/released admission.
Refresh or a changed source clears consent. Names and paths are escaped for
display; only the observed source UUID selects a node. Stop uses either the
button or explicitly selected F12 on that source. Selected-source interaction
with the desktop itself can be recorded when using the button.

One background worker keeps the same verified resident connection from catalogue
through admission, capture, Stop and complete-result download. It never launches
a service, reconnects or replays Start. Progress is coalesced and bounded;
terminal results survive a slow UI. UI frames perform no IPC or thread joins.

The existing Recording screen and its controls remain. Waiting, Recording,
Stopping and download progress are truthful; the timer starts at the first
observed Recording state. Window focus does not stop native capture and focused
events cannot enter it. Complete validated frames replace the draft atomically;
Save remains explicit. Cancellation, source loss, malformed replies, navigation
or close preserve the original draft and end the owned capture. Normal close
waits asynchronously for owned worker cleanup. Demonstration mode retains its
focused-window recorder and demonstration playback.

Use the already measured Linux source/capture/admission/frame interfaces and
accepted service client. No new vendor behavior, protocol/schema version,
dependency, access policy, hardware command or conformance claim is introduced.
Multi-source recording, system playback, automatic permission installation and
full Synapse parity remain required follow-up work.
