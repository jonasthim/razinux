use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply},
    naga_pro::stages::{Error, StageWrite, decode_observation, encode_query},
    protocol25::CommandStatus,
};

fn observation(payload: &[u8]) -> Result<razinux_protocol::naga_pro::stages::Observation, Error> {
    decode_observation(Reply {
        status: CommandStatus::Success,
        payload,
    })
}

#[test]
fn normal_configuration_query_uses_class_one_and_eighty_byte_payload() {
    let frame = encode_query(&mut Protocol25Encoder::default()).unwrap();
    assert_eq!(&frame[5..9], &[80, 4, 0x86, 1]);
    assert!(frame[9..88].iter().all(|byte| *byte == 0));
    assert_eq!(frame[88], 0xd3);
}

#[test]
fn write_packs_zero_based_rows_one_based_active_and_big_endian_axes() {
    let write = StageWrite::new(1, &[[1600, 3200], [20_000, 100]]).unwrap();
    let frame = write.encode(&mut Protocol25Encoder::default()).unwrap();
    assert_eq!(
        &frame[5..25],
        &[
            17, 4, 6, 1, 2, 2, 0, 6, 0x40, 0x0c, 0x80, 0, 0, 1, 0x4e, 0x20, 0, 100, 0, 0
        ]
    );
    assert!(frame[25..88].iter().all(|byte| *byte == 0));
}

#[test]
fn one_level_and_five_levels_have_exact_packet_size_overrides() {
    for (levels, active, size) in [(vec![[100, 100]], 0, 10), (vec![[1600, 1600]; 5], 4, 38)] {
        let frame = StageWrite::new(active, &levels)
            .unwrap()
            .encode(&mut Protocol25Encoder::default())
            .unwrap();
        assert_eq!(
            &frame[5..11],
            &[size, 4, 6, 1, (active + 1) as u8, levels.len() as u8]
        );
        assert!(
            frame[8 + usize::from(size)..88]
                .iter()
                .all(|byte| *byte == 0)
        );
    }
}

#[test]
fn rejects_invalid_setting_banks_before_encoding_any_frame() {
    let mut encoder = Protocol25Encoder::default();
    for levels in [vec![], vec![[1600, 1600]; 6]] {
        assert_eq!(
            StageWrite::new(0, &levels),
            Err(Error::StageCount(levels.len()))
        );
    }
    for active in [1, usize::MAX] {
        assert_eq!(
            StageWrite::new(active, &[[1600, 1600]]),
            Err(Error::ActiveStage(active))
        );
    }
    for invalid in [0, 50, 99, 101, 19_999, 20_001, u16::MAX] {
        for pair in [[invalid, 1600], [1600, invalid]] {
            assert_eq!(StageWrite::new(0, &[pair]), Err(Error::DpiValue(invalid)));
        }
    }
    assert_eq!(encode_query(&mut encoder).unwrap()[1], 0);
    assert_eq!(encode_query(&mut encoder).unwrap()[1], 1);
}

#[test]
fn decodes_only_advertised_rows_and_preserves_raw_ids_and_values() {
    let mut payload = vec![
        1, 2, 2, 0, 6, 0x40, 0x0c, 0x80, 0x12, 0x34, 7, 0, 1, 0xff, 0xff, 0, 0,
    ];
    payload.resize(80, 0);
    let result = observation(&payload).unwrap();
    assert_eq!(result.class_id, 1);
    assert_eq!(result.active_stage, 2);
    assert_eq!(result.stages.len(), 2);
    assert_eq!(
        (
            result.stages[0].id,
            result.stages[0].x,
            result.stages[0].y,
            result.stages[0].z
        ),
        (0, 1600, 3200, 0x1234)
    );
    assert_eq!(
        (result.stages[1].id, result.stages[1].x, result.stages[1].y),
        (7, 1, u16::MAX)
    );
    assert_eq!(result.padding_bytes, 63);
}

#[test]
fn structural_wire_capacity_is_distinct_from_naga_setting_limit() {
    let mut payload = vec![1, 11, 11];
    for id in 0..11 {
        payload.extend([id, 0, 100, 0, 100, 0, 0]);
    }
    assert_eq!(payload.len(), 80);
    let result = observation(&payload).unwrap();
    assert_eq!(result.stages.len(), 11);
    assert_eq!(result.padding_bytes, 0);
    payload[2] = 12;
    assert_eq!(observation(&payload), Err(Error::StageCount(12)));
}

#[test]
fn rejects_incomplete_banks_bad_selectors_active_counts_and_nonzero_padding() {
    for payload in [
        &[][..],
        &[1][..],
        &[1, 1][..],
        &[1, 1, 1][..],
        &[1, 1, 1, 0, 6, 0x40][..],
    ] {
        assert_eq!(
            observation(payload),
            Err(Error::PayloadLength(payload.len()))
        );
    }
    let good = vec![1, 1, 1, 1, 6, 0x40, 6, 0x40, 0, 0];
    for class_id in [0, 2, 255] {
        let mut bad = good.clone();
        bad[0] = class_id;
        assert_eq!(observation(&bad), Err(Error::Class(class_id)));
    }
    let mut bad = good.clone();
    bad[2] = 0;
    assert_eq!(observation(&bad), Err(Error::StageCount(0)));
    for active in [0, 2, 255] {
        let mut bad = good.clone();
        bad[1] = active;
        assert_eq!(
            observation(&bad),
            Err(Error::ActiveStage(usize::from(active)))
        );
    }
    let mut bad = good.clone();
    bad.resize(81, 0);
    assert_eq!(observation(&bad), Err(Error::PayloadLength(81)));
    let mut bad = good;
    bad.extend([0, 0, 1]);
    assert_eq!(observation(&bad), Err(Error::NonzeroPadding));
}

#[test]
fn non_success_status_never_becomes_an_observation() {
    for status in [
        CommandStatus::NewCommand,
        CommandStatus::Busy,
        CommandStatus::Failed,
        CommandStatus::Timeout,
        CommandStatus::NotSupported,
    ] {
        assert_eq!(
            decode_observation(Reply {
                status,
                payload: &[1, 1, 1, 1, 6, 0x40, 6, 0x40, 0, 0]
            }),
            Err(Error::DeviceStatus(status))
        );
    }
}

#[test]
fn readback_requires_full_count_active_values_and_expected_returned_ids() {
    let write = StageWrite::new(1, &[[1600, 3200], [20_000, 100]]).unwrap();
    let good = [
        1, 2, 2, 1, 6, 0x40, 0x0c, 0x80, 0, 0, 2, 0x4e, 0x20, 0, 100, 0, 0,
    ];
    assert_eq!(write.verify_readback(&observation(&good).unwrap()), Ok(()));
    for index in 0..good.len() {
        let mut bad = good;
        bad[index] ^= 1;
        if let Ok(result) = observation(&bad) {
            assert_eq!(
                write.verify_readback(&result),
                Err(Error::ReadbackMismatch),
                "index {index}"
            );
        }
    }
    // A valid but shorter or longer bank is not a successful write readback.
    for payload in [vec![1, 1, 1, 1, 6, 0x40, 0x0c, 0x80, 0, 0], {
        let mut extra = good.to_vec();
        extra[2] = 3;
        extra.extend([3, 0, 100, 0, 100, 0, 0]);
        extra
    }] {
        assert_eq!(
            write.verify_readback(&observation(&payload).unwrap()),
            Err(Error::ReadbackMismatch)
        );
    }
    // The vendor sentinel-based check accepts zero-first data without comparing.
    // Preserve that raw ID in an observation, but never certify application.
    let mut zero_first = good;
    zero_first[3] = 0;
    let raw = observation(&zero_first).unwrap();
    assert_eq!(raw.stages[0].id, 0);
    assert_eq!(write.verify_readback(&raw), Err(Error::ReadbackMismatch));
}
