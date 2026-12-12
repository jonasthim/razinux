# Wired Naga Pro on-board profile selection

The `naga-onboard-profile-write-lab` feature exercises active-profile
selection through a dummy USB controller. It is disabled in release builds.
The [Device page readback](naga-read-state.md) records the current hardware
observations separately.

## Recovered reference behaviour

REA 6.7.0 inspected Synapse middleware chunk 7846 from build 2611161215,
SHA-256 `e7b6477504d0e44b3b4bb3e7fb21c89217c8e754d31edb0c8f3ccff655fd34b1`.
Evidence `ev_07cdd1eb6daaeea6ef3124af094307336196f299c651345c56fbbcc363201237`
locates the command descriptor at bytes [1956642, 1956724), its reply
decoder at [1957495, 1957590), the wire encoder at [2039738, 2040306),
and the SDK cache update at [99495, 99679). The setter sends class
`05`, command `04`, with one byte carrying the requested profile ID.
The independent active-profile getter uses class `05`, command `84`.

The extracted functions ran offline with synthetic replies. A successful
setter acknowledgement with an empty payload updated the SDK cache while
the independent getter could still return the old ID. The function replay
receipt SHA-256 is
`9a0e1b38e8d9aa30cf894138119ba7eda1fe0074c2c100d00d27577cf6d6090c`.
This exercise establishes the behaviour of those functions. Current Synapse
UI behaviour and actual setter replies from firmware still need observation.

## Linux observations and validation policy

The physical wired Naga Pro `1532:008f` on firmware 2.1 reported mode 0/0,
active ID 1, one occupied profile and capacity 5. The raw list contained a
header of 5 followed by ID 1. The physical read-only capture SHA-256 is
`8ae956673026d7e1fe098a5ecba48d65cee3fd8e4b95f46d3d1ea9e68d8df412`.

The Rust lab uses firmware 2.1 and mode 0/0 as admission criteria and
requires two distinct, nonzero occupied IDs. It checks the baseline active
ID twice and requires the count, capacity and raw list to agree before
and after selection. The list header is preserved as an opaque byte.
The platform checks the same dummy USB generation around every report.
The lab sends one SET and confirms selection only after a correlated
acknowledgement and an independent active-ID read. A refused request or an
uncertain result invalidates the session. Restoration, when exercised, is
a separate selection with its own baseline checks and readback.

## Isolated USB results

Eight unprivileged client runs used Linux hidraw in a QEMU guest with
`dummy_hcd` and `raw_gadget`. The HID endpoint and baseline getters came
from prior capture. The gadget synthesised the second occupied slot, state
changes and setter replies. No host USB devices were passed into the guest.

| Case | HID exchanges | Observed requests and result |
| --- | ---: | --- |
| Select and restore | 28 | SET IDs 2 and 1, each followed by a matching active-ID read |
| Stale baseline | 3 | No SET |
| Missing target | 6 | No SET |
| Stale active-ID read, changed list, changed mode | 14 each | One SET per case, each unconfirmed |
| Refused SET | 9 | One SET, unconfirmed |
| Receiver | 0 | Rejected before reporting |

The trace verifier checked paired class, command and transaction IDs and
the active-ID replies following each successful setter acknowledgement.
The private receipt in `naga-onboard-profile-lab-current` has SHA-256
`e9d9e99f281456948943fd609093b2b37c36b0618b9c64a875790276d0f176c6`.
Physical selection, persistence, reconnect behaviour and other transports
remain unverified. The attached mouse only exposed one occupied profile.
