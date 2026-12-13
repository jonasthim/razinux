# Onboard profile metadata reads

The pinned Naga Pro and Huntsman V3 Pro middleware use the same read request
format for a 250-byte profile record. The shared [Rust codec](../../crates/razinux-protocol/src/profiles25.rs)
assembles the record for a specified slot. A complete raw record can be
compared before an edit and after restoration, including bytes that the
application does not display.

## Reference evidence

| Device and middleware build | Recovered request and reader | Replay receipt SHA-256 |
| --- | --- | --- |
| Naga Pro, product 143, 2611161215 | Chunk 7846 [2037822,2038467) and [880287,882306), REA `ev_68b9b78ce856cdfd9ce1fbd7c71de1ab0db19216948e300de95bf0b5d5428e00`. The chunk hash and the profile-list consumer are recorded in the [Naga name research](naga-read-state.md#names-for-additional-on-board-profiles). | `aaf9330b7972fe4babd6b9907925fcd142087470c8197213d9dd48193ca68977` |
| Huntsman V3 Pro, product 678, 2610210956 | Protocol chunk `0a9fd0c61d8f674565272502534e39ee7aae2a5f3ee820292890b29738643440` [168736,169377). Engine chunk 396 `f4003c3faefea376970ebd82bfa5196b264dd2c6a88f098dcf60ec8a0fa37446` [27858,29875). REA `ev_22c70035ef441c5306bffdfb97761751e8d8d8d25f7fb767824f267ab74d2712`. | `0360429eb37d3d6af13414b02df431349a46bb61157e476fbaeb407ba9f3003b` |

The request uses class `05`, command `88`, a slot byte, a two-byte offset
and two zero size bytes. For offsets 0, 64, 128 and 192, the packet declares
69, 69, 69 and 63 payload bytes. The paired renderer fixture replies return
the slot and offset, a separate size field, and 64, 64, 64 and 58 bytes of
the record. The Naga fixture populated the size field with the fragment
length. The Huntsman fixture populated it with 250. These are fixture
choices. The Rust read retains those fields as reported.

## Rust verification

The tests match every request from the two Naga name captures and three
Huntsman metadata checkpoints. They also verify each wire reply's
correlation and checksum. The assembler requires a successful status,
matching slot and offset, and the complete fragment payload before it
returns a record. Those validation checks are Rust policy. The tests reject
wrong slots, out-of-order offsets, short fragments and failed status.

The reader exposes the canonical GUID bytes, the UTF-8 name up to its
terminator, the owner bytes in the observed 64-byte reader field, and the
six trailing mapping-hash bytes. The untouched record remains available
for byte-for-byte comparison, including reserved fields and text that
cannot be decoded as UTF-8. In the Huntsman fixture the edit changed the
hash field and restoration recovered all 250 original bytes.

Both captures used pinned application code and simulated fragment replies.
The codec has no native device admission. A live read needs an eligible
occupied slot, independently observed device and interface identity, and
request and reply captures on the same connection. Physical restoration
also needs the relevant input observation and an independent assignment
read after restoration.

## Mapping hash transaction in the USB lab

The Huntsman V3 Pro build 2610210956 writes the profile record in four
class `05`, command `08` fragments. REA
`ev_22c70035ef441c5306bffdfb97761751e8d8d8d25f7fb767824f267ab74d2712`
records engine chunk 396 [50214,53279) and protocol chunk [168736,170005).
Their hashes are in the table above. The renderer wrote at offsets 0, 64,
128 and 192 and declared the 250-byte record size in each request. When
the hash changed, the first 244 bytes matched the original full record.
The repeated renderer capture has SHA-256
`0360429eb37d3d6af13414b02df431349a46bb61157e476fbaeb407ba9f3003b`.

The Rust lab transaction takes a complete record with its observed slot.
It copies every byte from the baseline except the six trailing hash bytes.
It reads the complete slot again before the first write, and sends no
writes if any baseline byte changed. It sends each fragment once. A failed
fragment or any difference in the subsequent full read leaves the outcome
unconfirmed. A restore is a separate transaction that requires the complete
edited record as its baseline. These are Razinux validation policies.

The Rust tests match the captured edit and restore fragments, with their
own transaction IDs, and verify all bytes of the readback. They also
exercise a changed owner before writing, rejection of a middle fragment,
and a correct hash accompanied by an incorrect owner after writing. The
feature is limited to the lab and exposes no native device operation.
