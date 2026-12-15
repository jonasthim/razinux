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

## Playback observation for a selected graph

Run `razinux audio-sinks --json` for a read-only playback observation.
The matching native session service exposes the same data through
`razinux service audio-sinks`. The JSON includes the PipeWire core
cookie, the playback sinks and any corroborated USB parents with their
current sysfs generations. The service reads one graph per request and
rejects an overlapping observation while that read is pending. Other
session clients can still request status.

In the isolated restart test, two different sinks reused object serial 15.
The same Razinux resident returned a different core cookie after the
restart and reported the intervening graph outage as unavailable. The
cookie and serial describe the observed graph. The EQ command checks both
before configuration and uses the observed Unix socket for its connection.

The live service response matched the four USB sinks in the direct
diagnostic. The query requires no Razer HID interface and submits no USB
reports. The headset Audio page remains unmapped.

| Private evidence in `resident-playback-observation-current` | SHA-256 |
| --- | --- |
| Live resident observation | `b4af3baae1613805046911dce3318ebc9c9ec59e62ba6f4f5b8fa5588e74fdd1` |
| Restart through the same resident | `8ecf92980b537440e9eaa4b7d5e2bac3df91ea0c1a9e19570cfa24308525df99` |

## Selecting a BlackShark sink for device-scoped EQ

The resident can start the existing playback equaliser for a selected USB
parent and a specific stereo sink in the current PipeWire graph. The model
check uses USB `1532:0528` and `1532:0555`, which are the products in the
pinned [2020 and 2023 playback driver evidence](blackshark-v2-pro-audio.md).
The selected USB generation comes from the playback observation, so it can
represent an ALSA endpoint independently of HID enumeration.

The caller supplies the graph cookie, sink serial, USB parent, local
reference path, gain curve and explicit consent. The resident reads fresh
PipeWire and sysfs metadata before starting the EQ worker. It compares the
selected USB vendor, product and generation to the sink's corroborated ALSA
parent. A product label can change without changing this identity. If the
graph cookie, sink, layout, or parent no longer matches, the route is refused.
The caller selects the serial explicitly when several sinks share a parent.
The existing worker also checks graph cookie and serial before creating the
filter.

The same session test exercises both recovered BlackShark IDs with synthetic
USB parents. It refused a stale generation, a serial reassigned to a
different unit of the same model, a reused serial on a restarted graph,
missing USB metadata, a non-stereo sink, and missing consent. The existing
EQ route lifecycle and playback discovery tests continue to exercise their
original entry points. A fresh read-only host observation confirmed four USB
sinks and no BlackShark. Headset Audio controls and playback on physical
BlackShark hardware remain open.

In a source build with the device-scoped EQ command, get a current graph
cookie, sink serial, and its USB parent path from `razinux service audio-sinks`.
The ordinary `razinux audio-sinks` diagnostic also prints the USB parent
path in its text output. Start EQ from the same user session as the resident.

```sh
razinux blackshark-eq resident start-usb "$USB_SYSFS_PATH" \
  --target-serial "$SINK_SERIAL" --target-cookie "$GRAPH_COOKIE" \
  --reference /path/to/thx_spatial.conf.json --gains /path/to/gains.json --consent
```

The command returns the resident job ID. Use `resident status` to check
whether the filter has loaded and `resident stop JOB_ID` to stop it. The CLI
first resolves the explicit USB path and sink in a resident observation.
The resident checks them again when it receives Start. A session test with
software providers reproduced a PipeWire graph change between those two
requests and confirmed no route started. It then submitted current data and
observed the requested serial entering the EQ provider.

### Checking the same USB device in the worker

The resident carries the selected USB parent into worker preparation in
the sealed launch data. The worker repeats the association check against
the graph on its pinned PipeWire socket before reserving or loading the
filter. It checks the graph cookie, stereo sink, ALSA path, USB IDs and USB
generation. A regression kept the PipeWire graph fixed and replaced the
kernel parent under the same path. The earlier selection was rejected and
a fresh selection of the replacement was accepted. This check uses the
measured Linux association rules above.

In an isolated PipeWire session with an active stereo sink and USB hidden,
the native worker refused an unavailable USB scope while the two playback
streams kept their existing links. The manual sink route still matched
3,584 aligned Windows reference frames per channel. Stop and sink removal
retired the filter, and the unrelated stream kept its sink. Physical
BlackShark playback remains open.

- Native rejection receipt SHA-256 `4134eadbec5bf13598613ffd33164bb214d6a253fd6105ec344a4044eba51882`
- Isolated graph and sample receipt SHA-256 `a5c5ca914be3d91ac7f623c6619cca26147cfce6a129e4cb0be60a23451fba56`
