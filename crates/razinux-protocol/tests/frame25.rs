use razinux_protocol::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};

#[test]
fn encodes_literal_firmware_and_big_endian_dpi_requests() {
    let mut encoder = Protocol25Encoder::default();
    let firmware = encoder.encode([2, 0, 0x81], &[], None).unwrap();
    assert_eq!(&firmware[..10], &[0, 0, 0, 0, 0, 2, 0, 0x81, 0, 0]);
    assert!(firmware[10..88].iter().all(|b| *b == 0));
    assert_eq!(&firmware[88..], &[0x83, 0]);

    let dpi = encoder
        .encode([7, 4, 5], &[1, 0x06, 0x40, 0x0c, 0x80, 0, 0], None)
        .unwrap();
    assert_eq!(
        &dpi[..15],
        &[0, 1, 0, 0, 0, 7, 4, 5, 1, 6, 0x40, 0x0c, 0x80, 0, 0]
    );
    assert_eq!(&dpi[88..], &[0xcd, 0]);
}

#[test]
fn transaction_ids_wrap_after_thirty_and_exclude_checksum() {
    let mut encoder = Protocol25Encoder::default();
    for expected in (0..=30).chain(0..=30).chain([0]) {
        let frame = encoder.encode([1, 0, 0x85], &[], None).unwrap();
        assert_eq!(frame[1], expected);
        assert_eq!(frame[88], 0x84);
    }
}

#[test]
fn applies_positive_size_override_and_truncates_to_declared_payload() {
    let mut encoder = Protocol25Encoder::default();
    let frame = encoder.encode([7, 4, 5], &[9, 8, 7, 6], Some(2)).unwrap();
    assert_eq!(&frame[5..12], &[2, 4, 5, 9, 8, 0, 0]);
    assert_eq!(frame[88], 2);
    let zero_override = encoder.encode([1, 0, 5], &[8, 99], Some(0)).unwrap();
    assert_eq!(&zero_override[5..11], &[1, 0, 5, 8, 0, 0]);
}

#[test]
fn bounds_full_payload_and_does_not_consume_a_transaction_on_rejection() {
    let mut encoder = Protocol25Encoder::default();
    for size in 81..=u8::MAX {
        assert_eq!(
            encoder.encode([size, 0, 1], &[], None),
            Err(EncodeError::PayloadSize(size))
        );
        assert_eq!(
            encoder.encode([1, 0, 1], &[], Some(size)),
            Err(EncodeError::PayloadSize(size))
        );
    }
    let frame = encoder.encode([80, 4, 6], &[0xa5; 80], None).unwrap();
    assert_eq!(frame[1], 0);
    assert!(frame[8..88].iter().all(|b| *b == 0xa5));
    assert_eq!(&frame[88..], &[0x52, 0]);
}

fn firmware_reply(status: u8) -> [u8; 90] {
    let mut reply = [0; 90];
    reply[..10].copy_from_slice(&[status, 0, 0, 0, 0, 2, 0, 0x81, 1, 2]);
    reply[88] = 0x80;
    reply
}

const FIRMWARE_REQUEST: [u8; 90] = {
    let mut frame = [0; 90];
    frame[5] = 2;
    frame[7] = 0x81;
    frame[88] = 0x83;
    frame
};

#[test]
fn decodes_correlated_payload_with_and_without_report_id() {
    let reply = firmware_reply(2);
    let decoded = decode_reply(&reply, &FIRMWARE_REQUEST).unwrap();
    assert_eq!(decoded.status, CommandStatus::Success);
    assert_eq!(decoded.payload, &[1, 2]);
    let mut prefixed = vec![0];
    prefixed.extend_from_slice(&reply);
    assert_eq!(decode_reply(&prefixed, &FIRMWARE_REQUEST).unwrap(), decoded);
}

#[test]
fn rejects_malformed_lengths_report_ids_sizes_and_checksums() {
    for len in (0..=89).chain(92..=128) {
        assert_eq!(
            decode_reply(&vec![0; len], &FIRMWARE_REQUEST),
            Err(ReplyError::Length(len))
        );
    }
    let mut prefixed = vec![1];
    prefixed.extend_from_slice(&firmware_reply(2));
    assert_eq!(
        decode_reply(&prefixed, &FIRMWARE_REQUEST),
        Err(ReplyError::ReportId(1))
    );
    let mut reply = firmware_reply(2);
    reply[5] = 81;
    assert_eq!(
        decode_reply(&reply, &FIRMWARE_REQUEST),
        Err(ReplyError::PayloadSize(81))
    );
    let mut reply = firmware_reply(2);
    reply[8] ^= 1;
    assert_eq!(
        decode_reply(&reply, &FIRMWARE_REQUEST),
        Err(ReplyError::Checksum)
    );
}

#[test]
fn rejects_stale_transactions_and_wrong_commands_before_status_interpretation() {
    for index in [1, 6, 7] {
        let mut reply = firmware_reply(2);
        reply[index] ^= 1;
        // Repair the checksum so this specifically exercises correlation.
        if index != 1 {
            reply[88] ^= 1;
        }
        assert_eq!(
            decode_reply(&reply, &FIRMWARE_REQUEST),
            Err(ReplyError::Correlation)
        );
    }
}

#[test]
fn keeps_device_status_separate_from_a_valid_frame() {
    for (status, expected) in [
        (0, CommandStatus::NewCommand),
        (1, CommandStatus::Busy),
        (2, CommandStatus::Success),
        (3, CommandStatus::Failed),
        (4, CommandStatus::Timeout),
        (5, CommandStatus::NotSupported),
        (99, CommandStatus::Failed),
    ] {
        assert_eq!(
            decode_reply(&firmware_reply(status), &FIRMWARE_REQUEST)
                .unwrap()
                .status,
            expected
        );
    }
}
