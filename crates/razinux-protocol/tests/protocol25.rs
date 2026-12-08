use razinux_protocol::protocol25::{
    CommandStatus as Status, get_command_send_status, is_chroma_effect, is_led_matrix_rgb_effect,
    is_led_state, is_set_device_mode,
};

#[test]
fn unprefixed_reply_statuses_follow_the_reference_mapping() {
    // A shifted status or command offset must fail these literal fixtures.
    let mut reply = [0xcc; 90];
    reply[6] = 0;
    reply[7] = 129;
    for (wire, expected) in [
        (0, Status::NewCommand),
        (1, Status::Busy),
        (2, Status::Success),
        (3, Status::Failed),
        (4, Status::Timeout),
        (5, Status::NotSupported),
        (6, Status::Failed),
        (225, Status::Failed),
        (255, Status::Failed),
    ] {
        reply[0] = wire;
        assert_eq!(
            get_command_send_status(&reply, [0, 129]),
            expected,
            "wire status {wire}"
        );
    }
}

#[test]
fn report_id_prefixed_replies_use_their_own_status_and_command_offsets() {
    let mut short = [0xcc; 65];
    short[..9].copy_from_slice(&[0xfa, 2, 0x24, 0, 0, 0, 3, 0, 129]);
    let mut long = [0xcc; 91];
    long[..9].copy_from_slice(&[0xff, 2, 0x24, 0, 0, 0, 3, 0, 129]);
    assert_eq!(get_command_send_status(&short, [0, 129]), Status::Success);
    assert_eq!(get_command_send_status(&long, [0, 129]), Status::Success);
    for (wire, expected) in [
        (0, Status::NewCommand),
        (1, Status::Busy),
        (2, Status::Success),
        (3, Status::Failed),
        (4, Status::Timeout),
        (5, Status::NotSupported),
        (255, Status::Failed),
    ] {
        short[1] = wire;
        long[1] = wire;
        assert_eq!(get_command_send_status(&short, [0, 129]), expected);
        assert_eq!(get_command_send_status(&long, [0, 129]), expected);
    }
}

#[test]
fn mismatched_reply_commands_never_become_successful_observations() {
    let mut reply = [0; 90];
    reply[6] = 0;
    reply[7] = 129;
    for wire_status in 0..=255 {
        reply[0] = wire_status;
        assert_eq!(
            get_command_send_status(&reply, [0, 132]),
            Status::NotSupported
        );
        assert_eq!(
            get_command_send_status(&reply, [1, 129]),
            Status::NotSupported
        );
    }
    let mut prefixed = [0; 65];
    prefixed[..9].copy_from_slice(&[0, 2, 0x24, 0, 0, 0, 3, 0, 129]);
    assert_eq!(
        get_command_send_status(&prefixed, [0, 132]),
        Status::NotSupported
    );
}

#[test]
fn unsupported_reply_lengths_fail_without_reading_a_partial_header() {
    for length in 0..=128 {
        if [65, 90, 91].contains(&length) {
            continue;
        }
        let bytes = vec![2; length];
        assert_eq!(
            get_command_send_status(&bytes, [2, 2]),
            Status::Failed,
            "length {length}"
        );
        assert!(!is_set_device_mode(&bytes));
        assert!(!is_led_matrix_rgb_effect(&bytes));
        assert!(!is_chroma_effect(&bytes));
        assert!(!is_led_state(&bytes));
    }
}

#[test]
fn device_mode_requires_the_reference_size_class_and_command() {
    let mut plain = [0; 90];
    plain[..8].copy_from_slice(&[0, 0x24, 0, 0, 0, 2, 0, 4]);
    let mut short = [0; 65];
    short[..9].copy_from_slice(&[0xfe, 0, 0x24, 0, 0, 0, 2, 0, 4]);
    let mut long = [0; 91];
    long[..9].copy_from_slice(&[0xff, 0, 0x24, 0, 0, 0, 2, 0, 4]);
    assert!(is_set_device_mode(&plain));
    assert!(is_set_device_mode(&short));
    assert!(is_set_device_mode(&long));
    for size in [0, 1, 3, 255] {
        plain[5] = size;
        short[6] = size;
        long[6] = size;
        assert!(!is_set_device_mode(&plain));
        assert!(!is_set_device_mode(&short));
        assert!(!is_set_device_mode(&long));
    }
    plain[5] = 2;
    plain[6] = 1;
    assert!(!is_set_device_mode(&plain));
    plain[6] = 0;
    plain[7] = 132;
    assert!(!is_set_device_mode(&plain));
}

#[test]
fn lighting_classification_matches_command_identity_not_status_or_payload_size() {
    // Classifiers identify the command; they do not prove an acknowledged write.
    for (header, expected) in [
        ([255, 0x24, 0, 0, 0, 255, 3, 10], (true, false, false)),
        ([255, 0x24, 0, 0, 0, 255, 15, 2], (false, true, false)),
        ([255, 0x24, 0, 0, 0, 255, 3, 0], (false, false, true)),
        ([255, 0x24, 0, 0, 0, 255, 3, 2], (false, false, false)),
        ([255, 0x24, 0, 0, 0, 255, 15, 10], (false, false, false)),
        ([255, 0x24, 0, 0, 0, 255, 0, 4], (false, false, false)),
    ] {
        let mut plain = [0; 90];
        plain[..8].copy_from_slice(&header);
        let mut short = [0; 65];
        short[0] = 0xfe;
        short[1..9].copy_from_slice(&header);
        let mut long = [0; 91];
        long[0] = 0xff;
        long[1..9].copy_from_slice(&header);
        for bytes in [&plain[..], &short[..], &long[..]] {
            assert_eq!(
                (
                    is_led_matrix_rgb_effect(bytes),
                    is_chroma_effect(bytes),
                    is_led_state(bytes)
                ),
                expected,
            );
        }
    }
}
