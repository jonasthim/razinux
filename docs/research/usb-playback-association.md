# USB playback sink association on Linux

`razinux audio-sinks` lists currently observed PipeWire playback targets
and their object serials. It excludes smart-filter sinks, such as the EQ's
own sink, which PipeWire inserts in front of the chosen target. The read-only
command accepts `--json` for the reported relationships.

## Measured Linux interface

A read-only PipeWire 1.6.12 snapshot on Linux 7.3.8 showed these
relationships. Sinks had a `device.id` and an `api.alsa.pcm.card` value.
The linked ALSA devices exposed `api.alsa.card`, `device.sysfs.path`
and USB IDs. Each reported kernel card path matched the canonical
`/sys/class/sound/cardN` entry. The nearest kernel `usb_device`
ancestor reported the same vendor and product IDs.
The sink nodes and their ALSA devices used two different WirePlumber
client IDs with the same server-reported process and user IDs.

| USB parent in that session | ALSA card | Observed playback serials |
| --- | ---: | --- |
| `6-6` | 4 | 69, 70, 71 |
| `3-2` | 0 | 254411 |
| `1-2.2` | 3 | None |

The three card 4 playback sinks had an input port for FL and FR. Card 0
reported an alternate playback layout. Card 3 exposed capture and
contributed no playback sinks. The Razinux diagnostic reproduced
these observations from the live session. It made no setting changes.
A BlackShark endpoint was absent from the Linux inventory.

| Private evidence in `usb-pipewire-playback-association-current` | SHA-256 |
| --- | --- |
| Selected live PipeWire properties | `4528f0dcdf815c34ccd9fe983dad1db1151e910a69a6994c42e93c8d38fc2871` |
| Live properties with client ownership | `91b651dc16a14851a660d2b5fb63779ebc8b31ca44a98793885ad53d4c128ca1` |
| Independent sysfs join | `ca97f46710af3ce88231426eab22c89b0003deb73eb0d24e396c7c07d8e4b827` |
| Razinux diagnostic output | `ab30b25f482579785fa35763db55da2a819cf0a62b797a9db361c006fe613373` |

The repeat returned the same diagnostic hash. The existing EQ command
also shares the graph reader and stereo port check. A regression run in
isolated PipeWire reproduced all 3,584 aligned Windows samples per channel
and restored the links after the route stopped.

An active-route regression observed the EQ's smart-filter sink alongside
the two independent playback targets. Discovery kept both targets and
excluded the filter sink. The repeat matched all 3,584 reference samples
per channel and preserved the unrelated stream. The comparison and
capture receipts are in `usb-pipewire-target-regression-current`.

## Association rule

The Rust diagnostic checks the sink's device reference, agreement
between the two card indices, the clients' reported process and user
IDs, the canonical kernel card path, and the nearest USB parent.
It checks that the sound card remains the same
while observing the path. Missing or disagreeing metadata leaves an
observed sink without a USB association. Duplicate graph serials are
omitted from the selectable results.

Several sinks can share one physical USB parent. The caller needs the
specific sink's current object serial and must verify the observation
again before routing. This relationship provides endpoint discovery
for USB audio. It leaves Razer-specific capabilities, physical
validation and automatic settings application open.
