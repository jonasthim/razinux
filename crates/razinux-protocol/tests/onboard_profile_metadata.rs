use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply, decode_reply},
    profiles25::{ProfileMetadata, ProfileRead, ReadError},
    protocol25::CommandStatus,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Capture {
    family: String,
    phase: String,
    slot: u8,
    first_transaction: u8,
    guid: String,
    name: String,
    owner: String,
    reported_sizes: [u16; 4],
    record: String,
    pairs: [Exchange; 4],
}

#[derive(Deserialize)]
struct Exchange {
    request: String,
    reply: String,
}

fn hex<const N: usize>(text: &str) -> [u8; N] {
    assert_eq!(text.len(), 2 * N);
    std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
}

fn captures() -> Vec<Capture> {
    serde_json::from_str(include_str!("fixtures/onboard-profile-metadata.json")).unwrap()
}

fn read_capture(capture: &Capture) -> ProfileMetadata {
    let read = ProfileRead {
        slot: capture.slot.try_into().unwrap(),
    };
    let mut encoder = Protocol25Encoder::default();
    // The pinned app issued earlier commands before the four captured reads.
    for _ in 0..capture.first_transaction {
        encoder.encode([0; 3], &[], None).unwrap();
    }
    let requests = read
        .fragments()
        .map(|request| request.encode(&mut encoder).unwrap());
    let responses: [[u8; 90]; 4] = std::array::from_fn(|i| hex(&capture.pairs[i].reply));
    let replies = std::array::from_fn(|i| {
        assert_eq!(requests[i], hex(&capture.pairs[i].request));
        decode_reply(&responses[i], &requests[i]).unwrap()
    });
    read.decode(replies).unwrap()
}

#[test]
fn matches_pinned_naga_and_huntsman_profile_reads() {
    // The pinned middleware produced the requests. Renderer fixtures supplied
    // the replies, including the two different interpretations of the size field.
    let captures = captures();
    assert_eq!(
        captures
            .iter()
            .map(|case| case.family.as_str())
            .collect::<Vec<_>>(),
        ["naga", "naga", "huntsman", "huntsman", "huntsman"]
    );
    for case in captures {
        let report = read_capture(&case);
        assert_eq!(report.as_bytes(), &hex(&case.record));
        assert_eq!(report.guid(), hex(&case.guid.replace('-', "")));
        assert_eq!(report.name().unwrap(), case.name);
        assert_eq!(report.owner(), case.owner.as_bytes());
        assert_eq!(report.reported_sizes(), case.reported_sizes);
    }
}

#[test]
fn compares_all_record_bytes_across_huntsman_edit_and_restore() {
    let cases = captures();
    let phase = |name| read_capture(cases.iter().find(|case| case.phase == name).unwrap());
    let baseline = phase("baseline");
    let edited = phase("edited");
    let restored = phase("restored");
    assert_eq!(baseline.mapping_hash(), b"a76e50");
    assert_eq!(edited.mapping_hash(), b"6911d5");
    assert_eq!(baseline.as_bytes()[..244], edited.as_bytes()[..244]);
    assert_eq!(restored.as_bytes(), baseline.as_bytes());
}

#[test]
fn refuses_to_assemble_a_partial_failed_or_misaddressed_read() {
    let case = captures().remove(0);
    let read = ProfileRead {
        slot: case.slot.try_into().unwrap(),
    };
    let mut wire: [[u8; 90]; 4] = case.pairs.map(|pair| hex(&pair.reply));
    let good = |wire: &[[u8; 90]; 4]| {
        read.decode(std::array::from_fn(|i| Reply {
            status: CommandStatus::Success,
            payload: &wire[i][8..8 + usize::from(wire[i][5])],
        }))
    };
    wire[2][8] = 5;
    assert_eq!(
        good(&wire),
        Err(ReadError::SelectorMismatch {
            offset: 128,
            returned_slot: 5,
            returned_offset: 128,
        })
    );
    wire[2][8] = case.slot;
    wire.swap(0, 1);
    assert_eq!(
        good(&wire),
        Err(ReadError::SelectorMismatch {
            offset: 0,
            returned_slot: case.slot,
            returned_offset: 64,
        })
    );
    wire.swap(0, 1);
    wire[3][5] -= 1;
    assert_eq!(
        good(&wire),
        Err(ReadError::PayloadLength {
            offset: 192,
            expected: 63,
            actual: 62,
        })
    );
    wire[3][5] += 1;
    let replies = std::array::from_fn(|i| Reply {
        status: if i == 1 {
            CommandStatus::Failed
        } else {
            CommandStatus::Success
        },
        payload: &wire[i][8..8 + usize::from(wire[i][5])],
    });
    assert_eq!(
        read.decode(replies),
        Err(ReadError::DeviceStatus {
            offset: 64,
            status: CommandStatus::Failed,
        })
    );

    wire[0][13 + 16] = 0xff;
    wire[3][13 + (200 - 192)] = 0xab;
    let report = good(&wire).unwrap();
    assert!(report.name().is_err());
    assert_eq!(report.as_bytes()[16], 0xff);
    assert_eq!(report.as_bytes()[200], 0xab);
}
