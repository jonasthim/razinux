use razinux_protocol::audio_nommo::{Command, EncodeError, REPORT_ID, ReplyError};
use razinux_protocol::frame25::{Protocol25Encoder, ReplyError as FrameError};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReferenceCase {
    value: u8,
    set: Vec<u8>,
    get: Vec<u8>,
    set_reply: Vec<u8>,
    get_reply: Vec<u8>,
}

#[derive(Deserialize)]
struct ReferenceProduct {
    product: u16,
    records: Vec<ReferenceCase>,
}

fn reference() -> Vec<ReferenceProduct> {
    serde_json::from_str(include_str!(
        "fixtures/audio-nommo-subwoofer-reference.json"
    ))
    .unwrap()
}

#[test]
fn exact_reference_packets_for_both_speakers_and_transaction_wrap() {
    let rows = reference();
    assert_eq!(
        rows.iter().map(|row| row.product).collect::<Vec<_>>(),
        [1370, 1372]
    );
    for row in rows {
        let mut encoder = Protocol25Encoder::default();
        assert_eq!(row.records.len(), 21);
        for case in row.records {
            let set = Command::SetSubwoofer(case.value)
                .encode(&mut encoder)
                .unwrap();
            let get = Command::GetSubwoofer.encode(&mut encoder).unwrap();
            assert_eq!(set.bytes().as_slice(), case.set);
            assert_eq!(get.bytes().as_slice(), case.get);
            assert_eq!(set.decode(&case.set_reply), Ok(case.value));
            assert_eq!(get.decode(&case.get_reply), Ok(case.value));
            let mut prefixed = vec![REPORT_ID];
            prefixed.extend(case.get_reply);
            assert_eq!(get.decode(&prefixed), Ok(case.value));
        }
    }
}

#[test]
fn invalid_input_and_reply_validation() {
    let mut encoder = Protocol25Encoder::default();
    for value in [0, 8, 255] {
        assert_eq!(
            Command::SetSubwoofer(value).encode(&mut encoder),
            Err(EncodeError::InvalidLevel(value))
        );
    }
    let set = Command::SetSubwoofer(1).encode(&mut encoder).unwrap();
    let case = &reference()[0].records[0];
    assert_eq!(set.bytes().as_slice(), case.set);
    let mut reply = case.set_reply.clone();
    for status in 0..=u8::MAX {
        if status == 2 {
            continue;
        }
        reply[0] = status;
        assert_eq!(
            set.decode(&reply),
            Err(ReplyError::DeviceStatus {
                status,
                retry: matches!(status, 0 | 1 | 3 | 4)
            })
        );
    }
    reply[0] = 2;
    reply[1] = 1;
    assert_eq!(
        set.decode(&reply),
        Err(ReplyError::Frame(FrameError::Correlation))
    );
    reply[1] = 0;
    reply[88] ^= 1;
    assert_eq!(
        set.decode(&reply),
        Err(ReplyError::Frame(FrameError::Checksum))
    );
    reply = case.set_reply.clone();
    reply[8] = 1;
    reply[88] ^= 1;
    assert_eq!(set.decode(&reply), Err(ReplyError::UnexpectedProfile(1)));
    reply = case.set_reply.clone();
    reply[5] = 1;
    reply[88] ^= 3;
    assert_eq!(set.decode(&reply), Err(ReplyError::PayloadLength(1)));
    let mut prefixed = vec![0];
    prefixed.extend(case.set_reply.clone());
    assert_eq!(
        set.decode(&prefixed),
        Err(ReplyError::Frame(FrameError::ReportId(0)))
    );
}
