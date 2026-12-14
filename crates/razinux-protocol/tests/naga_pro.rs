use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply},
    naga_pro::{
        Command, Error, PollingRate, Query, RECEIVER_PRODUCT_ID, Response, VIPER_MINI_PRODUCT_ID,
        WIRED_PRODUCT_ID,
    },
    protocol25::CommandStatus,
};

#[test]
fn encodes_literal_firmware_dpi_and_profile_polling_headers() {
    let mut encoder = Protocol25Encoder::default();
    for (command, bytes) in [
        (Command::FirmwareVersion, vec![2, 0, 0x81, 0, 0]),
        (
            Command::Dpi { class_id: 0 },
            vec![7, 4, 0x85, 0, 0, 0, 0, 0, 0, 0],
        ),
        (
            Command::SetDpi {
                class_id: 1,
                x: 1600,
                y: 3200,
            },
            vec![7, 4, 5, 1, 6, 0x40, 0x0c, 0x80, 0, 0],
        ),
        (
            Command::ProfilePolling { profile_id: 1 },
            vec![2, 0, 0x8e, 1, 0],
        ),
    ] {
        let frame = command.encode(&mut encoder).unwrap();
        assert_eq!(&frame[5..5 + bytes.len()], bytes.as_slice());
    }
}

#[test]
fn polling_choices_use_wire_period_codes_not_hertz() {
    for (rate, period) in [
        (PollingRate::Hz125, 8),
        (PollingRate::Hz500, 2),
        (PollingRate::Hz1000, 1),
    ] {
        let mut encoder = Protocol25Encoder::default();
        let frame = Command::SetProfilePolling {
            profile_id: 3,
            rate,
        }
        .encode(&mut encoder)
        .unwrap();
        assert_eq!(&frame[5..10], &[2, 0, 14, 3, period]);
        assert_eq!(
            Command::ProfilePolling { profile_id: 3 }.decode(Reply {
                status: CommandStatus::Success,
                payload: &[3, period]
            }),
            Ok(Response::ProfilePolling {
                profile_id: 3,
                rate
            })
        );
    }
}

#[test]
fn checks_both_dpi_axes_against_the_model_range_and_step_before_encoding() {
    for value in [0, 50, 99, 101, 149, 19999, 20001, u16::MAX] {
        for (x, y) in [(value, 1600), (1600, value)] {
            let mut encoder = Protocol25Encoder::default();
            assert_eq!(
                Command::SetDpi { class_id: 0, x, y }.encode(&mut encoder),
                Err(Error::DpiValue(value))
            );
            assert_eq!(Command::FirmwareVersion.encode(&mut encoder).unwrap()[1], 0);
        }
    }
    for value in [100, 150, 1600, 20000] {
        assert!(
            Command::SetDpi {
                class_id: 0,
                x: value,
                y: value
            }
            .encode(&mut Protocol25Encoder::default())
            .is_ok()
        );
    }
}

#[test]
fn decodes_firmware_and_big_endian_dpi_payloads() {
    assert_eq!(
        Command::FirmwareVersion.decode(Reply {
            status: CommandStatus::Success,
            payload: &[2, 17]
        }),
        Ok(Response::Firmware {
            major: 2,
            minor: 17
        })
    );
    assert_eq!(
        Command::Dpi { class_id: 1 }.decode(Reply {
            status: CommandStatus::Success,
            payload: &[1, 6, 0x40, 0x0c, 0x80, 0, 0]
        }),
        Ok(Response::Dpi {
            class_id: 1,
            x: 1600,
            y: 3200,
            z: 0
        })
    );
}

#[test]
fn receiver_firmware_keeps_the_dongle_commands_and_replies_separate() {
    let mut encoder = Protocol25Encoder::default();
    for (query, header, payload, expected) in [
        (
            Query::ReceiverFirmwareVersion {},
            [2, 0, 0x91],
            [2, 1].as_slice(),
            Response::ReceiverFirmware { version: [2, 1] },
        ),
        (
            Query::ReceiverExtendedFirmwareVersion {},
            [4, 0, 0x93],
            [2, 1, 0, 0].as_slice(),
            Response::ReceiverExtendedFirmware {
                version: [2, 1, 0, 0],
            },
        ),
    ] {
        assert!(query.supports_usb_product(RECEIVER_PRODUCT_ID));
        assert!(!query.supports_usb_product(WIRED_PRODUCT_ID));
        assert!(!query.supports_usb_product(VIPER_MINI_PRODUCT_ID));
        let command = Command::from(query);
        let frame = command.encode(&mut encoder).unwrap();
        assert_eq!(&frame[5..8], &header);
        assert_eq!(&frame[8..88], &[0; 80]);
        let response = command
            .decode(Reply {
                status: CommandStatus::Success,
                payload,
            })
            .unwrap();
        assert_eq!(response, expected);
        assert!(query.matches_response(&response));
        assert!(!Query::FirmwareVersion {}.matches_response(&response));
        assert!(!Query::ExtendedFirmwareVersion {}.matches_response(&response));
        assert!(
            command
                .decode(Reply {
                    status: CommandStatus::Success,
                    payload: &payload[..payload.len() - 1],
                })
                .is_err()
        );
    }
}

#[test]
fn extended_firmware_matches_the_wired_naga_observation() {
    let query = Query::ExtendedFirmwareVersion {};
    assert!(query.supports_usb_product(WIRED_PRODUCT_ID));
    assert!(!query.supports_usb_product(RECEIVER_PRODUCT_ID));
    assert!(!query.supports_usb_product(VIPER_MINI_PRODUCT_ID));

    let command = Command::from(query);
    let frame = command.encode(&mut Protocol25Encoder::default()).unwrap();
    assert_eq!(&frame[5..12], &[4, 0, 0x87, 0, 0, 0, 0]);
    let response = command
        .decode(Reply {
            status: CommandStatus::Success,
            payload: &[2, 1, 0, 0],
        })
        .unwrap();
    assert_eq!(
        response,
        Response::ExtendedFirmware {
            major: 2,
            minor: 1,
            internal: 0,
            reserved: 0,
        }
    );
    assert!(query.matches_response(&response));
    assert!(!Query::FirmwareVersion {}.matches_response(&response));

    let legacy_payload = &[2, 1];
    assert_eq!(
        command.decode(Reply {
            status: CommandStatus::Success,
            payload: legacy_payload,
        }),
        Err(Error::PayloadLength {
            expected: 4,
            actual: legacy_payload.len(),
        })
    );
}

#[test]
fn rejects_truncated_payloads_wrong_selectors_and_unknown_periods() {
    for (command, size) in [
        (Command::FirmwareVersion, 2),
        (Command::Dpi { class_id: 0 }, 7),
        (Command::ProfilePolling { profile_id: 0 }, 2),
    ] {
        for actual in [0, size - 1, size + 1, 80] {
            assert_eq!(
                command.decode(Reply {
                    status: CommandStatus::Success,
                    payload: &vec![0; actual]
                }),
                Err(Error::PayloadLength {
                    expected: size,
                    actual
                })
            );
        }
    }
    assert_eq!(
        Command::Dpi { class_id: 1 }.decode(Reply {
            status: CommandStatus::Success,
            payload: &[0; 7]
        }),
        Err(Error::SelectorMismatch)
    );
    assert_eq!(
        Command::ProfilePolling { profile_id: 1 }.decode(Reply {
            status: CommandStatus::Success,
            payload: &[0, 1]
        }),
        Err(Error::SelectorMismatch)
    );
    for period in [0, 3, 4, 5, 10, 255] {
        assert_eq!(
            Command::ProfilePolling { profile_id: 1 }.decode(Reply {
                status: CommandStatus::Success,
                payload: &[1, period]
            }),
            Err(Error::PollingPeriod(period))
        );
    }
}

#[test]
fn failed_or_busy_device_replies_never_become_setting_values() {
    for status in [
        CommandStatus::NewCommand,
        CommandStatus::Busy,
        CommandStatus::Failed,
        CommandStatus::Timeout,
        CommandStatus::NotSupported,
    ] {
        assert_eq!(
            Command::FirmwareVersion.decode(Reply {
                status,
                payload: &[1, 2]
            }),
            Err(Error::DeviceStatus(status))
        );
    }
}

#[test]
fn global_polling_and_device_mode_are_distinct_from_profile_polling() {
    let mut encoder = Protocol25Encoder::default();
    let mode = Command::DeviceMode.encode(&mut encoder).unwrap();
    assert_eq!(&mode[5..10], &[2, 0, 0x84, 0, 0]);
    let global = Command::Polling.encode(&mut encoder).unwrap();
    assert_eq!(&global[5..10], &[1, 0, 0x85, 0, 0]);
    assert_eq!(
        Command::DeviceMode.decode(Reply {
            status: CommandStatus::Success,
            payload: &[0, 0]
        }),
        Ok(Response::DeviceMode {
            mode: 0,
            parameter: 0
        })
    );
    assert_eq!(
        Command::DeviceMode.decode(Reply {
            status: CommandStatus::Success,
            payload: &[3, 1]
        }),
        Ok(Response::DeviceMode {
            mode: 3,
            parameter: 1
        })
    );
    assert_eq!(
        Command::Polling.decode(Reply {
            status: CommandStatus::Success,
            payload: &[1]
        }),
        Ok(Response::Polling {
            rate: PollingRate::Hz1000
        })
    );
    assert_eq!(
        Command::ProfilePolling { profile_id: 1 }.decode(Reply {
            status: CommandStatus::Success,
            payload: &[1, 2]
        }),
        Ok(Response::ProfilePolling {
            profile_id: 1,
            rate: PollingRate::Hz500
        })
    );
}

#[test]
fn malformed_global_status_payloads_fail_without_guessing_a_rate() {
    assert_eq!(
        Command::Polling.decode(Reply {
            status: CommandStatus::Success,
            payload: &[0]
        }),
        Err(Error::PollingPeriod(0))
    );
    assert_eq!(
        Command::Polling.decode(Reply {
            status: CommandStatus::Success,
            payload: &[]
        }),
        Err(Error::PayloadLength {
            expected: 1,
            actual: 0
        })
    );
    assert_eq!(
        Command::DeviceMode.decode(Reply {
            status: CommandStatus::Success,
            payload: &[0]
        }),
        Err(Error::PayloadLength {
            expected: 2,
            actual: 1
        })
    );
}
#[test]
fn read_only_query_bodies_round_trip_and_require_matching_reply_kinds_and_selectors() {
    use razinux_protocol::naga_pro::Query;
    for query in [
        Query::FirmwareVersion {},
        Query::DeviceMode {},
        Query::Polling {},
        Query::Dpi { class_id: 0 },
        Query::ProfilePolling { profile_id: 1 },
    ] {
        let bytes = serde_json::to_vec(&query).unwrap();
        assert_eq!(serde_json::from_slice::<Query>(&bytes).unwrap(), query);
        assert!(!query.matches_response(&Response::Dpi {
            class_id: 99,
            x: 100,
            y: 100,
            z: 0
        }));
    }
    let query = Query::Dpi { class_id: 3 };
    let reply = Response::Dpi {
        class_id: 3,
        x: 1600,
        y: 1600,
        z: 0,
    };
    assert!(query.matches_response(&reply));
    assert!(!Query::ProfilePolling { profile_id: 1 }.matches_response(&reply));
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert_eq!(serde_json::from_slice::<Response>(&bytes).unwrap(), reply);
    assert!(
        serde_json::from_str::<Query>(r#"{"query":"set_dpi","class_id":0,"x":800,"y":800}"#)
            .is_err()
    );
}
