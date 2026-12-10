# Native input enable/disable scheduling

A bounded REA6.7.0/Ghidra12.1.4 pass traced eight additional functions in
mapping_engine.dll 1.3.17.2, SHA-256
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
0x127c40→0x1312da→0x126b5e→queued0x126cb0, then continuation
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

A later static pass recovers those two continuations on the same mapping DLL
1.3.17.2 subject. Function0x127170 removes a delegate-owned object and posts the
moved continuation with `OnCleanupBeforeShutdownOnThread`. Function0x12f4ce
calls0x12f562, clears its receiver's +0x38 object, then invokes the continuation.
The helper calls that object's virtual+0x10 with a constructed callback wrapper.
Its concrete object/vtable target and wrapper bodies remain unresolved. Included
assembly confirms the incoming receiver at a call whose pseudocode omitted the
argument. Callback posting/deletion is still not delivered release or cancellation
completion, and no new Rust vendor behavior follows from this static result.

Private `native-decompilation/session-1796868670317` retains five complete
canonical records, independently mapped/hashed PE function ranges and closed
provider receipts. Continuation evidence is
`ev_047ef68409714fc56a5fb31190f4f351500cb45f29149730864db0a75bad1914`;
object cleanup evidence is
`ev_55663236e635121ef42022f85295f7879524594d5858f9e979fc37a62a3e2153`;
virtual-call evidence is
`ev_3d3938be3df93caa157b3ea8b94111252ab0a2016dcbfa4d5567c39e7c5ce087`.
No new reference runtime or physical operation was measured in this pass.

A bounded follow-up resolves the two wrapper targets supplied by0x5e2a6:
0x549d0 is exactly one RET byte, while0x519b0 returns for a null pointer and
otherwise branches to0x2a198c. That five-byte thunk jumps to0x1b4330; its
expanded pseudocode reaches another indirect dispatch whose concrete operation
is unresolved. These callback bodies do not make the separate receiver+0x38
virtual+0x10 cleanup operation a no-op or establish completed releases.

Private `native-decompilation/session-1796874072569` retains five canonical
records and three new function dossiers. Root independently checked all 19
manifest files, inclusive PE ranges and exact branch displacements. The large
third dossier was recovered through retained evidence after a transport limit,
without repeating analysis. Callback-body evidence:
`ev_271770cfaea1abf7e5037d74ecc510933bdf84ccb23676b98d7b37abf1cb2a63`;
conditional branch:
`ev_35bab6e4522c58191e96fdd96a5ef6189200bb248881cb0a0dec241b5d39adff`;
thunk:
`ev_69ab5b6b74c6a8730468f696434f72054c7d33f620f8dd71e8b0fdb0b5b8f556`.
Provider closure and observed process absence are retained. The pinned subject
is unchanged; this pass did not refresh installed identity, execute vendor code
or add a runtime/hardware/DSP acceptance claim.

See the [actual activation attempt](native-macro-playback-runtime.md) and
[remaining compatibility work](../parity.md).


### Bounded constructor/assignment follow-up

A separate offline REA pass on the same mapping_engine.dll 1.3.17.2
(`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`)
found exact assignment bytes at RVA0x12f444: it calls factory0x134e10,
installs the returned pointer at its own receiver+0x38 and conditionally deletes
the displaced object. The factory allocates0xd0, invokes constructor0x134e44
and returns that pointer. This resolves the next concrete constructor boundary.

A constructor candidate0x12f2c2 binds table0x2f36f8 and zeros+0x38. Its full
object-flow association, and that of the assignment helper, with the earlier
cleanup receiver remain unproved. Shared offsets/nearby code are insufficient
class identity. Constructor0x134e44's table and the virtual+0x10 target remain
unanalysed in that earlier pass; the next bounded pass below resolves those
bytes. No native cancellation-completion or delivered-release claim follows.

Full evidence IDs: assignment bytes
`ev_e42e60e15c2a0afa8a8728c9ae56f4ca804ce03c8f05a1ef9cdc5ac6559850f9`;
constructor candidate
`ev_66dda79b7072c77f551f06480834d7fc591c9b5e6d4764183f5e91f9c6caab7e`;
factory
`ev_68ea5e42a93b675d7a8050f24be83b29aec704a594aac18b291af49473cb6a38`.
The second of three new dossiers,0x12f9b2, proved a mapping predicate rather
than an assignment; its provisional filename does not establish that role.

Private session1796876269965 retains five complete canonical records,27 hashed
files, inclusive PE ranges, exact call/field bytes and provider closure. Root
independently checked every manifest file, nine source ranges, ten branch/field
checks and the candidate table's RIP-relative address. No installed identity was
refreshed in this static pass. Subsequent read-only [UI discovery](implementation-evidence.md#fresh-read-only-macro-ui-discovery) rechecked the App Engine, ASAR and mapping-module file hashes unchanged. No
vendor execution, VM/driver/device/configuration operation or new Rust vendor
behavior occurred; hardware/DSP equivalence remains unverified.

### Constructed endpoint and cancellation boundary

The next offline REA pass uses the same mapping_engine.dll 1.3.17.2 and SHA-256
`c64e539437b50da2b1f2e4155d8cbb0fb1c3e1ebaad894caf509bad97e9857f9`.
Constructor RVA0x134e44 carries `EndpointImpl` diagnostics from
`endpoint_impl_win.cc`, installs primary table0x2f3e00 and secondary table0x2f3e38.
The primary table's exact +0x10 entry resolves to0x1352c0. This is diagnostic
wording and source bytes, not a separately recovered RTTI or physical endpoint
identity. The unexpanded base initializer still receives the incoming argument.

The resolved slot conditionally calls the PE import `KERNEL32.dll!CancelIo`
on the carrier at receiver+0x68, handles a supplied callback and calls0x135334.
It does not test the CancelIo return. The latter function conditionally detaches
stored callbacks and submits them to the previously traced task-posting helper.
Its diagnostic is `MaybeFireShutdownCallback`. The carrier/storage helpers and
the producers of its outstanding-state field remain unexpanded.

These are recovered code facts. No new runtime behavior was measured. Full
object-flow binding from this construction/assignment chain to the earlier
cleanup receiver remains unproved. A call to CancelIo or callback posting does
not establish completed I/O cancellation, delivered releases or Rust/Linux,
hardware, firmware or DSP equivalence. No Rust vendor behavior is chosen from
this pass.

Private session1796882322564 retains exactly three dossiers and one table read,
four complete canonical records and22 hashed files. Constructor evidence:
`ev_fa38e88ab7ad9fa49ab0de51566c42e89d947f8f8fa7b9bfe61e54e70ca96a8a`;
slot evidence:
`ev_c35fa796f0c77165acdc91eee1bbd9a84411c3019c8eedb4f7c5701b3605b887`;
callback boundary:
`ev_36e34476247f6bdce53584e5247459c0c05c0a95dd065c2c23e9caaa33abb7f5`.
Root independently reconciled the manifest, PE exception ranges, table bytes,
import lookup and18 call/branch/field checks. REA6.7.0/Ghidra12.1.4 provider closure
and client/server/JVM absence are retained. No VM, media, guest, driver/device or
vendor runtime operation occurred.
