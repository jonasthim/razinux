# Native input frame recording — development candidate

Current unreleased source extends the accepted resident key recorder with Linux
button, relative motion and wheel frames. Session protocol8 and private
workspace schema5 replace the earlier formats. Old workspace files are refused
unchanged; no migration or compatibility adapter is provided before1.0.
Published alpha.9 assets remain unchanged.

The implementation is under milestone validation. Its transport prerequisite
is [the independently checked C/Rust measurement](linux-relative-motion.md).
The single milestone review found four Important and one Minor issue; one
correction pass addresses output ownership, strict nested shapes, report-drain
pacing, first-Completed publication deadlines and admission help. Corrected
source passes699 ordinary tests (0 failed/1 ignored), four explicit native GUI
checks, formatting, strict workspace Clippy and the locked build. Corrected
native acceptance and exact-source CI remain pending.
Unit tests do not establish hardware or vendor equivalence.

## Use and result

Build the source and stop an older resident with its matching binary. From an
active desktop session, run `razinux service run`. In another terminal:

```sh
razinux recording-sources
razinux record-input --source /dev/input/eventX --consent --stop-after-ms 5000 > draft.json
```

Choose an actually observed source. Metadata establishes neither access nor
stable identity. Keep it idle and release its keys/buttons for admission.
The installed Razer USB access rule does not grant event-node access; automatic
installer-managed event permissions remain unfinished. Never run the app as
root or grant broad access to unrelated input nodes.

The timer requests Stop after the first observed Recording phase; it is not an
exact-duration or atomic cutoff guarantee. Without a timer, F12 is the default
Stop key. `--stop-key CODE` reserves that Linux code; `--stop-key none` requires
a timer. The previous `record-keys` command is removed.

Only a completed, validated unsaved JSON draft goes to stdout. Capture errors,
unsupported input, removal, loss, clock errors and limits discard the draft.
There is no automatic save, input grab, permission repair or retry.

## Stored intent and completion

Each step contains `LinuxInputFrame.samples`; its `at_us` is the report time.
Samples keep ordered macro-relative microsecond timestamps and typed Linux key
edges or signed relative counts. The first meaningful sample starts at0; its
report can be later. Supported axes are X/Y, vertical/horizontal wheel and both
high-resolution wheel codes. There is no pixel conversion, scaling, summing of
opposing deltas or deduplication between wheel streams.

Duplicate key Downs, unowned Ups, autorepeat and auxiliary MSC_SCAN retain the
recorder filtering policy. Native finish groups required held key releases in
one synthetic frame. These are generated releases, not an observed report.
Configured Stop Down and its suffix are excluded; the retained prefix and
releases use the original report boundary.

Frames have at most4096 samples; input samples and steps are each bounded
by65536, simultaneous held input by256 and duration by24h. Completed JSON is
bounded by16MiB and transferred in8192-byte chunks under one15s read deadline.
Identity, count, byte length, offsets, named object shapes, timing and ownership
are checked. Stop retains its original2s budget through encoding and worker
retirement. Nonpartial Pending is not a kernel queue fence.

A required monotonic `reports` status counter includes consumed reports even
when their samples are filtered. The CLI drains progress promptly, yielding1ms
after64 progressing polls and backing off10ms on idle. Timer checks remain on
every iteration. This avoids imposing a100-report/s limit; it does not promise
lossless capture at every device rate.

The editor shifts every sample equally when editing a frame's report time;
individual samples are not edited there. Player uses one grouped-output call
per report, with an explicit unsupported default. Potentially partial writes
retain release duties and bounded fair cleanup. GUI Test remains a labelled
demonstration. A guaranteed unsupported/no-write result restores prior ownership;
an uncertain output failure retains possible Down leases for cleanup.

GUI global source selection/consent, system playback, multi-source capture,
screen/foreground coordinates, installer access, vendor conformance and
physical/DSP acceptance remain full1.0 requirements. This milestone implements
Linux integration policy; it asserts no new Razer behavior or setting write.
