# Linux virtual-input output bounds

The Rust output adapter accepts up to 256 samples per API call. The native
macro runner uses a smaller report bound based on Linux evdev measurements.
The initial C-only experiment measured an experimental six-axis descriptor
independently of the Rust scheduler and resident.

## Measured kernel behavior

The guest used Linux 6.18.67-1-cachyos-lts, uinput 5, 24-byte input events, TCG,
one CPU and 512 MiB RAM. Its minimal descriptor advertised A, left mouse button
and six relative axes, without extra absolute or multitouch capabilities.
Writers and the independent observer ran as UID 1000. No host input, USB transfer,
network, shared filesystem or disk passthrough was used.

The writer sent one sample batch and a separate SYN_REPORT, matching pinned
evdev 0.13.2's ordering. Every tested write returned its full byte count.

| Authored nonzero relative samples | Observed samples | Kernel reports | Loss markers |
| --- | --- | --- | --- |
| 256 | 256, exact order/code/value | 19 | 0 |
| 512 | 275 | 21 | 1 SYN_DROPPED |
| 4096 | 1383 | 102 | 6 SYN_DROPPED |

The lossless 256-sample case contained 18 inserted SYN_REPORTs with value 1 after
14 samples each, then four samples and the explicit report with value 0.
A separate small case preserved signed/opposing/repeated values, high-resolution axes and signed
integer extremes. Two zero relative values were filtered by the kernel.

The observer read concurrently in batches of at most 128 events. These losses
describe that burst, reader and scheduling setup; they are not a universal
capacity limit. A successful write is not evidence that every consumer received
every sample. Earlier 200-sample input experiments advertised extra multitouch
capabilities and cannot establish the minimal descriptor's output behavior.

All 275 rows in the lossless 256-sample trace carried MONOTONIC 2,141,896 µs.
The sample write was bracketed 2,141,816..2,148,190 µs; the separate final report
write occurred 2,148,191..2,148,569 µs. The event timestamp therefore preceded that later write; it
must not be labelled delivery time. Independent read/write clock intervals were
retained.

Explicit release and abrupt writer exit 42 both produced the observed A/left
button ups. All four writers and four classifier children were reaped; owned
nodes disappeared, and QEMU exited 0 normally and was reaped. This establishes
the tested kernel cleanup paths, not compositor acknowledgements.

## Source interpretation

Upstream v6.18.67 estimates a packet from advertised relative/absolute and
multitouch capabilities plus fixed overhead. It appends a synthetic sync when
its value buffer fills. Ordinary explicit flush resets the cached timestamp;
the synthetic-buffer flush follows a different branch. These source facts are
consistent with the measured 14-sample boundaries and shared timestamp. They do
not establish byte identity with the patched CachyOS kernel. [Input core source](https://github.com/gregkh/linux/blob/v6.18.67/drivers/input/input.c)

Evdev allocates a per-client ring from the device packet hint, rounded to a power
of two. Uinput accepts events individually within a write, permits rescheduling,
and checks supplied timestamps. Neither a full write nor a kernel timestamp is
an application-level delivery receipt. [Evdev source](https://github.com/gregkh/linux/blob/v6.18.67/drivers/input/evdev.c),
[uinput source](https://github.com/gregkh/linux/blob/v6.18.67/drivers/input/misc/uinput.c)

The exact fetched blobs and SHA-256 digests are retained privately. Kernel
source interpretation and direct runtime measurements remain separate evidence.

## Actual desktop classification metadata

A separate probe on Linux 7.3.8-1-cachyos with udevadm 262 created four temporary
virtual descriptors sequentially through pinned evdev 0.13.2. It emitted no input
events and opened no event-device streams. Existing ordinary-user uinput access
was used; no permission policy, rules or physical devices were changed.

Each descriptor had an exact nonce name and BUS_VIRTUAL identity 0006/0000:0000/v1.
Bounded udev processing and initialization checks bound properties to its current
sysfs path. Observations came from the installed udev/hwdb environment, including
existing input-remapper integration; they are not isolated input_id results.

| Descriptor | Present ID_INPUT_* properties |
| --- | --- |
| A + left button + four relative axes | KEY, MOUSE |
| A only | KEY |
| Wheel only | KEY |
| Ordinary keyboard whitelist + pointer buttons + six relative axes | KEY, KEYBOARD, MOUSE |

All four also had ID_INPUT=1. Missing properties are reported as absent rather
than inferred from intended capabilities. In particular, a macro-derived A-only
descriptor did not receive the keyboard tag. The broader keyboard/pointer
descriptor is a measured candidate for the output policy, not proof of actual
keyboard, pointer or application delivery.

The helper completed in 0.295 s; all four owned sysfs paths and device nodes were
removed. Its exact supervisor reported process-group disappearance and reaping;
numeric probe/udev child PIDs were not retained, so no independent numeric/global
process census is claimed. Root separately reconciled source/binary pins, all 28
sealed files, descriptor bitmaps, nonce/path/initialization records and flags,
and found no remaining nonce path or readable matching executable. The private
classification manifest SHA-256 is
`4c9b26f8f7b38f4ca72d69deec054407de8d6e368bfb725b761230433d8c4876`.

## Remaining acceptance

The guest's four udevadm 262 classification attempts terminated with SIGILL 4
before properties. No trap PC or guest CPU flags were retained, so the cause
is unproved. An ELF baseline note does not resolve it. No classification or
compositor support follows from those failed attempts.

The shipping Rust adapter still has four axes and a 256-event bound. Do not widen
it by assuming this C experiment proves lossless 4096-sample playback, silently
split/drop/rescale recorded frames, or advertise fictitious multitouch support
to enlarge buffers. Libinput/compositor handling, actual application delivery,
input-access installation, scheduling and vendor conformance remain open.

Root independently reconciled all 92 sealed files, packed source/delivered rows,
clock/write receipts, embedded init/module hashes, unchanged product source and
cleanup. The private packet is
`linux-output-wide-measure/session-1796908444008456926`, manifest SHA-256
`24a23ffa9835f8b6a34cdd23d45730139827e2e24543b0b98b232892e68a4824`.
This finding changes the playback plan; it is not a new working feature.

## Rust scheduler to uinput

The development runner prepares a complete Linux-native macro before opening
its output device. It accepts explicitly recorded EV_KEY codes and all six
Linux relative axes. The caller supplies the monotonic clock and trigger.
A recorded frame remains one output batch at its report time. Individual
sample offsets remain part of the recording. The runner releases its own
held keys on cancellation and drops the device after a scheduling or writer
failure.

An independent evdev reader in the owned Linux 6.18.67-1-cachyos-lts guest
observed an eight-key keyboard-only report end in a kernel-inserted SYN_REPORT
with value 1. The development runner sets its per-report maximum to seven
samples. It rejects the entire macro before opening uinput when a frame is
wider, a relative sample is zero, a key belongs to a different namespace,
or a press or release conflicts with the macro's owned inputs.

The ordinary-user guest writer used the Rust runner. The reader checked exact
event order, values, SYN_REPORT boundaries, signed motion, distinct main and
keypad Enter codes and both high-resolution wheel axes. Four cases passed:
Play once, the seven-key frame limit, explicit cancellation and release of a
While held trigger. Both cancellation cases emitted the two owned key-up
events and skipped the later authored frames. All four virtual devices were
removed and the QEMU processes reaped. The private receipt SHA-256 is
`70ba571c00e598853c52102c625828aa4e210c95669e31cf4359af6ed8af7209`.

## One-shot resident playback

The development CLI runs an exact-name saved macro through the ordinary-user
resident. The command requires explicit consent. Each invocation plays the
macro once and leaves its saved run mode as entered. Playback is owned by the
requesting connection and saved workspace generation.

```sh
razinux play-macro --name 'Linux macro' --consent
```

The service permits one run at a time. An isolated worker validates and owns
the prepared Linux input, clocks playback monotonically and releases its
held inputs. The resident requests cancellation on an explicit stop, a
workspace commit, loss of the owner connection or service shutdown. Status
reports completion only after a worker acknowledgement. The service tests
exercise consent, stale generation, exclusivity, peer ownership, explicit
stop, a workspace commit and socket disconnect without opening uinput.

The production CLI, resident and guarded worker ran as UID 1000 in the owned
Linux 6.18.67-1-cachyos-lts guest. An independent C observer attached to the
virtual evdev device and recorded exact event order, values and report
boundaries with all six relative axes. The authoring fixture allowed 350 ms
before the first frame for the observer to attach. In the complete CLI run it
left 150 ms after the final frame. The explicit Stop and disconnect cases
released the two held inputs and skipped the later authored frames. All three
virtual devices disappeared and each resident and guest exited cleanly.

| Path | Observed evdev rows, including synchronisation |
| --- | ---: |
| CLI one-shot completion | 18 |
| Explicit Stop RPC | 14 |
| Owner socket disconnect | 14 |

Private guest receipt SHA-256
`3c8ce9811fb8060805889d741dcd01ae1a4a703b8943494a977e260fb8098d67`.
The measurement covers a reader that was already listening when the first
frame ran. A separate 4 ms macro delivered all 18 rows to an attached reader
in three trials. In three otherwise equivalent trials, a reader that tried
to reopen the node 50 ms after first discovering it found the device already
gone. The CLI exited successfully in those trials. An independent reader's
startup delay can determine whether it sees a short run.

## Xorg admission and application observation

An isolated playback worker on Xorg now waits for an enabled, attached XI2
slave whose name **and** Device Node property match the worker's own Linux
virtual output. The check is read-only and the worker starts the playback
clock after acceptance. An unavailable or unresponsive Xorg server ends the
run before the scheduler starts. This uses the workspace's locked x11rb
version with the XInput extension enabled.

The Rust scheduler and virtual input adapter ran under UID 1000 in the owned
Linux 6.18.67-1-cachyos-lts guest with Ubuntu's Xorg package
2:21.1.12-1ubuntu1.9 and libinput 1.25.0-1ubuntu3.7. The worker's Rust XI2
check admitted the exact node and rejected a different instance name. A
separate C observer then confirmed the focused window and pointer location
before the Rust program started. Two variants performed the same four input
reports. One advertised only the program's used controls. The other
advertised the previously measured keyboard and pointer ranges through
dormant steps that did not execute.

| Variant | udev classification | Raw Linux rows | XI2 events in the focused window |
| --- | --- | ---: | ---: |
| Program controls | Mouse | 14 | 11 |
| Expanded ranges | Keyboard and mouse | 14 | 11 |

Both supplied A press/release, left click, pointer motion and the authored
scroll directions. Xorg delivered its own window events, including wheel
button events, from the exact attached source. Counts describe different
layers of the same input. The mixed source without the udev keyboard flag
still delivered both key edges in this setup. Both sources were removed and
both guests exited normally. Private receipt SHA-256
`91e39745b379846beaef9a7a69cd088c50fb6fde56734fe3efcf45a0249f3364`.

A follow-up booted the same Xorg stack with a focused XI2 observer before
launching the production CLI and resident. The CLI completed successfully
in three independent guests. The observer attributed events to the Xorg
slave IDs logged for the exact Razinux virtual source.

| Macro | Authored length | XI2 events in the focused window |
| --- | ---: | --- |
| Keyboard | 2 ms | A press and release |
| Mouse | 2 ms | Pointer motion and left button press and release |
| Mixed | 4 ms | A press and release, pointer motion, left button press and release, and wheel events in both authored directions |

The production tests used no authored leading or trailing delay. The
window observer's normal shutdown drained its event queue. The resident and
each isolated guest exited normally. Private receipt SHA-256
`0bbe7809441c1b91ea49e2a0788186297c6df2ec41852390cb7c2cb0fb5968de`.

The tested Xorg seat admitted the program's minimal descriptor and
delivered these short runs. The vendor reference is tracked in
[Macro producer and activation observations](native-macro-playback-runtime.md).


## Wayland portal observation

A separate Rust probe ran on a private KWin 6.8.4 Wayland session. Its zbus
5.19.0 client created a RemoteDesktop portal session, requested keyboard
and pointer control, and waited for the portal's consent response. It passed
the resulting Unix socket to reis 0.7.1 and waited for the keyboard and
pointer devices to resume before sending input. The test activated the
standard consent button in its own desktop and D-Bus namespaces. It did
not request screen sharing or retain a grant.
[RemoteDesktop portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html) ·
[Emulated Input sender](https://libinput.pages.freedesktop.org/libei/api/group__libei-sender.html)

| Test | Observed result |
| --- | --- |
| Allow | The focused Qt window received a key press and release, relative motion, a left-button press and release, and horizontal and vertical scrolling. The portal session closed normally. |
| Deny | The portal returned response 1 and closed the session. The probe received no EIS socket and the window received no test input. |
| Drop the EIS connection while a key and the left button are held | The same observer saw a key release and no left-button release. The portal session closed. The compositor's internal button state was not measured. |

The allowed probe sent discrete scroll values of -120 horizontally and
120 vertically. Qt reported angle deltas of 120 and -120, respectively,
then a zero-delta scroll event. This establishes the tested EIS-to-Qt path.
Evdev wheel-pair conversion and longer schedules still require their own
Linux measurements. Cancellation needs explicit input release before
retiring the connection, and recovery after an unexpected disconnect needs
independent verification.

These measurements used a standalone Rust probe in an isolated desktop. The
private three-run receipt has SHA-256
`c12879475134af5f5fbfd0fab542db49f0e13791c52e6ed417fec71773278152`.

## Resident Wayland macro playback

The CLI now runs the same saved-macro scheduler over Xorg virtual input or
a Wayland RemoteDesktop session. The Wayland playback worker requests only
the keyboard and pointer access used by the macro, keeps the grant for one
run, and waits for resumed EIS devices. It closes the outstanding request
when the client stops during consent. During playback, an explicit Stop
releases owned keys and buttons before ending emulation and closing the
session. The worker uses the existing zbus and async-io workspace dependencies
for the consent flow, rustix for monotonic event time, and reis 0.7.1 for EIS.
[Portal requests](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Request.html) ·
[EIS device frames](https://libinput.pages.freedesktop.org/libei/interfaces/ei_device/index.html)

The adapter preserves the order of button edges relative to one contiguous
group of pointer motion or scroll samples. It converts the legacy wheel
step to v120 where a report supplies no high-resolution axis and uses the
high-resolution value where both are present. Reports with repeated edges
for one key or separated motion or scroll groups are rejected before the
permission request. [EIS scroll interface](https://libinput.pages.freedesktop.org/libei/interfaces/ei_scroll/index.html)

The production CLI, resident and guarded worker ran on KWin 6.8.4 with
RemoteDesktop portal version 2. The test isolated the desktop, D-Bus,
network and device namespaces. Its Qt event observer was a different
process from the playback worker.

| Test | Result |
| --- | --- |
| Allow | The focused window received A press and release, pointer movement before a left click, and one 120-unit scroll event on each requested axis. |
| Deny | The CLI reported cancellation. The observer received no playback events. |
| Stop while consent was open | The owning client received cancellation. The observer received no playback events. |
| Stop with A and the left button held | The observer received the matching releases before the macro's scheduled release time. |

Each run ended with no matching portal request or session object and a clean
resident exit. The later build passed the independent keyboard, mouse and
mixed Xorg guest regressions. Wayland receipt SHA-256
`292453120609f56e3cc76cce153037cfc7643e4a925d5df2704607e9f1c2c6c6`.
Xorg receipt SHA-256
`0dbc46f3844ba1967928c393ae321d06abd9754fca1d1ca9aa1243e244356862`.
Other compositors, held or repeating triggers, abrupt process loss and
equivalent Synapse scheduling remain open.

## Desktop macro test

The Macros page **Test** action runs the selected saved macro once using
the resident one-shot service. The GUI waits three seconds so the user can
switch to a target app. Playback may then wait for the desktop's permission
dialog. The saved trigger mode and steps are preserved. Edits must be saved
before testing. A separate service connection owns the run and rejects a
stale workspace generation. **Stop test**, navigation and window close
request cancellation. Navigation and normal close wait for the worker
result. Demo mode displays its own event log.

The Rust desktop, service and playback worker ran together on private
KWin Wayland 6.8.4. The test activated the desktop's actual accessibility
controls and portal prompt. An independent focused Qt window recorded
input with an authored **Toggle** macro on disk.

| Test | Result |
| --- | --- |
| Allow | The focused window received exactly one A press and release. The editor reported completion. |
| Deny, Stop during consent, Stop during the focus delay | No macro input reached the observer. The editor reported cancellation. |
| Stop, navigate away or close with A held | The focused window received the A release before the authored ten-second hold ended. The desktop finished stopping, opened Profiles or exited, respectively. |
| Workspace changed after load | The editor reported the generation conflict before a portal request was made. |

Every case ended with no matching portal request or session object and a
clean resident exit. Private receipt SHA-256
`080be430fa112b4dbb9b802a10a7fd4e021fa8a5c0732b9cc74d58bc18631e86`.
This verifies the original Razinux Test workflow on KDE Wayland. The
Xorg scheduler has its own CLI evidence above.

The exact alpha.26 packages passed the same KDE Wayland cases and
additional demo and resident reuse checks. The alpha.26 desktop ran once
through the published alpha.25 resident in the same workspace. All ten
playback cases preserved the saved generation and document and closed
their portal objects. The packaged receipt SHA-256 is
`142cbb99984206cce7d04bc64269ebb053814119c34c3958aea6ea6f47643342`.
The native Test action on other display stacks and device-bound macro
triggers are still awaiting acceptance.
