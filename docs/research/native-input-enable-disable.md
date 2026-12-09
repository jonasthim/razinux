# Native input enable/disable scheduling

A bounded REA6.7.0/Ghidra12.1.4 pass traced eight additional functions in
mapping_engine.dll1.3.17.2, SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
These are static recovered facts; no enable/disable export was invoked.

The concrete USB input interface is at object+0x88, with vtable RVA0x2e8e18.
Its disable/enable slots resolve to RVA0x6a490/0x6aa10, shared with the input
base class. They conditionally enqueue a common task with Boolean0/1 and labels
NotifyActiveMappingDisabled/Enabled. The shared task locks and traverses stored
state, reaches execution helper0x794e8 and removes gathered lookup entries.
The helper's action semantics and predicate meanings remain unrecovered.

A subsequent six-procedure pass traced helper0x794e8 to the Windows dispatcher
0xad0cc or alternate0xaeafe. The default dispatcher has separate numeric action
cases; a complete enum/schema association and delivered output are unrecovered.
An executor constructor initializes the pair at+0x50/+0x58 as a manual-reset
and an auto-reset event, both initially unsignalled. Shutdown uses that same
pair before queuing cleanup. The generic timed waiter polls the first event
to interrupt a delay and uses the second for a timer-assisted blocking wait.
The input device also uses this waiter with its own separate pair at+0x3a8;
these pair instances must not be conflated. Per-action cancellation argument
binding, owned release and completed cleanup still need recovery/measurement.

The manager's OnDisableActiveMapping task0x57090 visits stored objects and invokes
a helper that polls a Windows handle with timeout zero. If it is not signalled,
another helper calls SetEvent on two handles. It does not distinguish timeout
from wait failure, check SetEvent results or wait for completed cancellation.
Its final bookkeeping path updates execution counts and may enqueue an execution
completion callback. These observations identify signalling and queued work;
they do not prove a macro stopped or keys/buttons were released.

The preceding manager pass showed the process flag changes before child helpers;
the public callback follows those scheduling helpers. Neither the flag nor an
acknowledgement certifies completion of the queued device or manager tasks.
Runtime ordering between those tasks is unmeasured. USB inheritance does not
establish the concrete tables of BLE, external or OS-hooking classes.

Canonical evidence includes:

- Disable: `ev_ccb4309c5172551a2e5a67793244c1fb52f25dd5f121cf17b7264adf4b39e432`.
- Enable: `ev_1e6f52e65af2c9982cec4d19338b612c306f32d6bcf41ce707612d1209ccd3ec`.
- Shared task: `ev_d0bd008dabbf19a6eb7721496c29277959b13299e3362376d18b244b47d0d6b6`.
- Manager task: `ev_4c21ae76b8897deaf51d85bb2695bd3b2467ec1344df26cf5201d8b7eeb2f530`.

Private session `native-decompilation/session-1796851009545` retains sixteen
complete canonical records, constructor/table/RTTI bytes, all eight independently
hashed inclusive function ranges and seven source-matched memory reads. The
provider and owned decompilers closed. Vendor payloads and decompiler bodies
remain private. Next recover execution/cancellation consumers and measure native
output; do not model these exports as flag-only operations.

Follow-up private session `native-decompilation/session-1796852060509` retains
fifteen canonical records over six new procedures, source-range/table checks and
closed-provider receipts. Dispatcher evidence is
`ev_7015927b18b7c23c701d9b2a1f76c33eb731ada1c7f09b65dc2717c8d8cd7850`;
timed-wait evidence is
`ev_2920fdfbf909fb1e2ab02cac24dcedd11a16666bf36f339802fc874a06c2ef93`.

A further current-subject pass resolves factory0x5ec3c: it allocates an executor,
invokes the known constructor, pools its pointer and returns it. Caller0xa9240
passes that pointer into execution and active-container insertion helpers.
The exact manager-node field binding remains behind those insertion helpers.
Assembly retains the incoming manager pointer for the factory call; a decompiler
displayed zero there, so the pseudocode argument was not adopted as a fact.
One traced cleanup branch, when executor+0x70 is null, reaches
0x127c40→0x1312da→0x126b5e→queued0x126cb0, then an unrecovered continuation
0x127170 or0x12f4ce. This still establishes neither
delivered releases nor completed cancellation.

Private session `native-decompilation/session-1796854629276` retains eight
canonical records over six new procedures, independent source-range hashes,
assembly corroboration and provider closure. Construction evidence is
`ev_d29faa66dc2dccab8fb70d24a603d66efd73c7b1485d79bac6747854dda088c4`;
cleanup evidence is
`ev_edeb5569df9552d5acdc0cac9e8b27339c2d28658fd228e871845c198fa6cb48`.
The [implementation evidence index](implementation-evidence.md) records the
fresh installed app/driver hash comparison and separates the remaining claims.

See the [actual activation attempt](native-macro-playback-runtime.md) and
[remaining compatibility work](../parity.md).
