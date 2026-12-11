//! Naga stage and list reads from measured firmware 2.1 in mode 0, plus an
//! offline reference edit and synthetic replies. These tests run without hardware.
use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply, decode_reply},
    naga_pro::{
        Command, Error, Query, RECEIVER_PRODUCT_ID, Response, WIRED_PRODUCT_ID, battery_percent,
    },
    protocol25::CommandStatus,
};
use serde_json::{Value, json};

fn query(name: &str) -> Query {
    serde_json::from_value(json!({"query": name})).unwrap()
}
fn is_wired_only(query: Query) -> bool {
    query.supports_usb_product(WIRED_PRODUCT_ID) && !query.supports_usb_product(RECEIVER_PRODUCT_ID)
}
fn decode(name: &str, payload: &[u8]) -> Response {
    Command::from(query(name))
        .decode(Reply {
            status: CommandStatus::Success,
            payload,
        })
        .unwrap()
}
fn bytes(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn read_state_queries_emit_recovered_getters_without_mode_or_setting_writes() {
    for (name, header, selector) in [
        ("serial", [22, 0, 0x82], 0),
        ("edition", [3, 0, 0x86], 0),
        ("sideplate", [1, 0, 0xb9], 0),
        ("active_profile", [1, 5, 0x84], 0),
        ("profile_count", [1, 5, 0x80], 0),
        ("profile_capacity", [1, 5, 0x8a], 0),
        ("profile_list", [80, 5, 0x81], 0),
        ("normal_stages", [80, 4, 0x86], 1),
    ] {
        let frame = Command::from(query(name))
            .encode(&mut Protocol25Encoder::default())
            .unwrap();
        assert_eq!(&frame[5..8], &header, "{name}");
        assert_eq!(frame[8], selector, "{name}");
        assert!(frame[9..88].iter().all(|b| *b == 0), "{name}");
        assert!(serde_json::from_value::<Query>(json!({"query":name,"set_mode":3})).is_err());
    }
}

#[test]
fn scalar_observations_preserve_raw_values_instead_of_defaulting_or_mapping_identity() {
    // Unknown values are synthetic; raw getter fields do not assert support.
    for (name, payload, expected) in [
        (
            "edition",
            vec![255, 17, 91],
            json!({"response":"edition","keyboard_layout":255,"edition":17,"firmware_id":91}),
        ),
        (
            "sideplate",
            vec![254],
            json!({"response":"sideplate","status":254}),
        ),
        (
            "active_profile",
            vec![239],
            json!({"response":"active_profile","profile_id":239}),
        ),
        (
            "profile_count",
            vec![0],
            json!({"response":"profile_count","count":0}),
        ),
    ] {
        let observed = decode(name, &payload);
        assert!(query(name).matches_response(&observed));
        assert_eq!(serde_json::to_value(&observed).unwrap(), expected);
        assert_eq!(
            serde_json::from_value::<Response>(expected).unwrap(),
            observed
        );
        assert!(!query("serial").matches_response(&observed));
    }
}

#[test]
fn fixed_read_state_replies_reject_wrong_lengths_and_unsuccessful_status() {
    for (name, required) in [
        ("serial", 22),
        ("edition", 3),
        ("sideplate", 1),
        ("active_profile", 1),
        ("profile_count", 1),
        ("profile_capacity", 1),
    ] {
        for size in [0, required - 1, required + 1, 80] {
            let payload = vec![0; size];
            assert!(
                Command::from(query(name))
                    .decode(Reply {
                        status: CommandStatus::Success,
                        payload: &payload
                    })
                    .is_err(),
                "{name} size {size}"
            );
        }
        for status in [
            CommandStatus::Busy,
            CommandStatus::Failed,
            CommandStatus::Timeout,
            CommandStatus::NotSupported,
        ] {
            assert!(
                Command::from(query(name))
                    .decode(Reply {
                        status,
                        payload: &vec![0; required]
                    })
                    .is_err()
            );
        }
    }
}

#[test]
fn measured_profile_capacity_is_independent_of_count_and_list_total() {
    let getter = query("profile_capacity");
    assert!(is_wired_only(getter));
    let command = Command::from(getter);
    let mut encoder = Protocol25Encoder::default();
    for _ in 0..7 {
        Command::from(query("active_profile"))
            .encode(&mut encoder)
            .unwrap();
    }
    let request = command.encode(&mut encoder).unwrap();
    assert_eq!(
        request.as_slice(),
        bytes(
            "000700000001058a00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008e00"
        )
    );
    let captured = bytes(
        "00020700000001058a05000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008b00",
    );
    let observed = command
        .decode(decode_reply(&captured, &request).unwrap())
        .unwrap();
    assert_eq!(observed, Response::ProfileCapacity { maximum: 5 });
    assert!(getter.matches_response(&observed));
    assert!(!query("profile_count").matches_response(&observed));
    assert!(!query("profile_list").matches_response(&observed));
    let wire = serde_json::to_value(&observed).unwrap();
    assert_eq!(wire, json!({"response":"profile_capacity","maximum":5}));
    assert_eq!(serde_json::from_value::<Response>(wire).unwrap(), observed);
}

#[test]
fn wired_battery_queries_match_the_measured_getters_and_keep_raw_samples() {
    let mut encoder = Protocol25Encoder::default();
    for _ in 0..4 {
        Command::FirmwareVersion.encode(&mut encoder).unwrap();
    }
    for (query, expected, outgoing, incoming) in [
        (
            Query::ChargingStatus {},
            Response::ChargingStatus { raw: 1 },
            "000400000002078400000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008100",
            "00020400000002078400010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008000",
        ),
        (
            Query::BatteryLevel {},
            Response::BatteryLevel { raw: 255 },
            "000500000002078000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008500",
            "00020500000002078000ff0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000007a00",
        ),
    ] {
        assert!(query.supports_usb_product(WIRED_PRODUCT_ID));
        assert!(query.supports_usb_product(RECEIVER_PRODUCT_ID));
        let command = Command::from(query);
        let request = command.encode(&mut encoder).unwrap();
        assert_eq!(request.as_slice(), bytes(outgoing));
        let reply = bytes(incoming);
        let decoded = command
            .decode(decode_reply(&reply, &request).unwrap())
            .unwrap();
        assert!(query.matches_response(&decoded));
        assert_eq!(decoded, expected);
        assert!(matches!(
            command.decode(Reply {
                status: CommandStatus::Success,
                payload: &[1, 200]
            }),
            Err(Error::SelectorMismatch)
        ));
    }
    assert_eq!(
        decode("charging_status", &[0, 255]),
        Response::ChargingStatus { raw: 255 }
    );
    // The pinned renderer evaluated these raw values with synthetic responses.
    for (raw, expected) in [(0, 0), (1, 0), (127, 49), (128, 50), (254, 99), (255, 100)] {
        assert_eq!(battery_percent(raw), expected);
    }
}

#[test]
fn wired_power_settings_match_the_two_supported_getters() {
    let mut encoder = Protocol25Encoder::default();
    for _ in 0..4 {
        Command::FirmwareVersion.encode(&mut encoder).unwrap();
    }
    for (query, expected, outgoing, incoming) in [
        (
            Query::IdleSleepTimeout {},
            Response::IdleSleepTimeout { seconds: 60 },
            "000400000002078300000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008600",
            "000204000000020783003c000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000ba00",
        ),
        (
            Query::CriticalBatteryThreshold {},
            Response::CriticalBatteryThreshold { raw: 13 },
            "000500000001078100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008700",
            "0002050000000107810d000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008a00",
        ),
    ] {
        assert!(query.supports_usb_product(WIRED_PRODUCT_ID));
        assert!(query.supports_usb_product(RECEIVER_PRODUCT_ID));
        let command = Command::from(query);
        let request = command.encode(&mut encoder).unwrap();
        assert_eq!(request.as_slice(), bytes(outgoing));
        let reply = bytes(incoming);
        let result = command
            .decode(decode_reply(&reply, &request).unwrap())
            .unwrap();
        assert_eq!(result, expected);
        assert!(query.matches_response(&result));
    }
    assert_eq!(
        decode("idle_sleep_timeout", &[1, 44]),
        Response::IdleSleepTimeout { seconds: 300 },
    );
    assert_eq!(battery_percent(13), 5);
}

#[test]
fn measured_stage_bank_survives_typed_worker_serialisation_with_raw_ids() {
    // Actual class1 response: active3/count5, IDs1..5, 400..6400 on each axis,
    // Z0 and 42 zero padding bytes. Captured independently before this feature.
    let payload = bytes(
        "010305010190019000000203200320000003064006400000040c800c80000005190019000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
    );
    let observed = decode("normal_stages", &payload);
    let expected = json!({"response":"normal_stages","bank":{"class_id":1,"active_stage":3,"stages":[
        {"id":1,"x":400,"y":400,"z":0},{"id":2,"x":800,"y":800,"z":0},
        {"id":3,"x":1600,"y":1600,"z":0},{"id":4,"x":3200,"y":3200,"z":0},
        {"id":5,"x":6400,"y":6400,"z":0}],"padding_bytes":42}});
    assert_eq!(serde_json::to_value(&observed).unwrap(), expected);
    assert!(query("normal_stages").matches_response(&observed));
    assert_eq!(
        serde_json::from_value::<Response>(expected.clone()).unwrap(),
        observed
    );
    for field in ["bank", "row"] {
        let mut malformed = expected.clone();
        let target = if field == "bank" {
            &mut malformed["bank"]
        } else {
            &mut malformed["bank"]["stages"][0]
        };
        target
            .as_object_mut()
            .unwrap()
            .insert("extra".into(), Value::Bool(true));
        assert!(serde_json::from_value::<Response>(malformed).is_err());
    }
    let mut wrong_class = payload.clone();
    wrong_class[0] = 0;
    let mut nonzero_padding = payload.clone();
    nonzero_padding[79] = 1;
    for malformed in [payload[..37].to_vec(), wrong_class, nonzero_padding] {
        assert!(
            Command::from(query("normal_stages"))
                .decode(Reply {
                    status: CommandStatus::Success,
                    payload: &malformed
                })
                .is_err()
        );
    }
}

#[test]
fn measured_short_profile_list_is_retained_without_inventing_missing_ids() {
    let observed = decode("profile_list", &[5, 1]);
    assert_eq!(
        serde_json::to_value(&observed).unwrap(),
        json!({"response":"profile_list","value":{"reported_total":5,"returned":[1]}})
    );
    assert!(query("profile_list").matches_response(&observed));
    assert!(
        Command::from(query("profile_list"))
            .decode(Reply {
                status: CommandStatus::Success,
                payload: &[]
            })
            .is_err()
    );
    assert!(
        Command::from(query("profile_list"))
            .decode(Reply {
                status: CommandStatus::Success,
                payload: &[0; 81]
            })
            .is_err()
    );
}

#[test]
fn serial_display_filters_printable_ascii_but_retains_all_raw_bytes() {
    use razinux_protocol::naga_pro::ReportedSerial;
    let mut raw = [0; 22];
    raw[..9].copy_from_slice(&[65, 0, 66, 31, 32, 126, 127, 255, 90]);
    let observed = decode("serial", &raw);
    assert_eq!(
        observed,
        Response::Serial {
            value: ReportedSerial { raw }
        }
    );
    let Response::Serial { value } = observed else {
        panic!("wrong reply")
    };
    assert_eq!(value.display_ascii(), "AB ~Z");
    assert_eq!(value.raw, raw);
    assert_eq!(ReportedSerial { raw: [0; 22] }.display_ascii(), "");
}

#[test]
fn profile_list_completeness_does_not_replace_count_with_available_bytes() {
    use razinux_protocol::naga_pro::ProfileListObservation;
    for (payload, ids, complete) in [
        (vec![5, 1], vec![1], false),
        (vec![2, 9, 7], vec![9, 7], true),
        (vec![0], vec![], true),
        (vec![1, 0, 0, 0], vec![0], true),
    ] {
        let Response::ProfileList { value } = decode("profile_list", &payload) else {
            panic!("wrong reply")
        };
        assert_eq!(
            value,
            ProfileListObservation {
                reported_total: payload[0],
                returned: payload[1..].into()
            }
        );
        assert_eq!(value.ids(), ids);
        assert_eq!(value.is_complete(), complete);
    }
}

#[test]
fn typed_worker_correlation_rejects_malformed_nested_observations() {
    for bank in [
        json!({"class_id":0,"active_stage":1,"stages":[{"id":1,"x":400,"y":400,"z":0}],"padding_bytes":0}),
        json!({"class_id":1,"active_stage":1,"stages":[],"padding_bytes":0}),
        json!({"class_id":1,"active_stage":0,"stages":[{"id":1,"x":400,"y":400,"z":0}],"padding_bytes":0}),
        json!({"class_id":1,"active_stage":1,"stages":[{"id":1,"x":400,"y":400,"z":0}],"padding_bytes":71}),
    ] {
        let observed: Response =
            serde_json::from_value(json!({"response":"normal_stages","bank":bank})).unwrap();
        assert!(!query("normal_stages").matches_response(&observed));
    }
    let observed: Response = serde_json::from_value(
        json!({"response":"profile_list","value":{"reported_total":80,"returned":vec![1;80]}}),
    )
    .unwrap();
    assert!(!query("profile_list").matches_response(&observed));
}

#[test]
fn wired_stage_edit_matches_reference_requests_and_requires_the_entire_readback() {
    use razinux_protocol::{
        frame25::decode_reply,
        naga_pro::stages::{StageWrite, decode_observation, encode_query},
    };
    // Provenance and the difference between physical and simulated observations
    // are recorded in docs/research/naga-read-state.md.
    let frames: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("fixtures/naga-wired-stage-edit.json")).unwrap();
    let mut encoder = Protocol25Encoder::default();
    // The pinned middleware run started the normal edit at transaction 6.
    for _ in 0..6 {
        encode_query(&mut encoder).unwrap();
    }
    let intent =
        StageWrite::new(2, &[[400; 2], [800; 2], [1650; 2], [3200; 2], [6400; 2]]).unwrap();
    assert_eq!(
        intent.encode(&mut encoder).unwrap().as_slice(),
        bytes(&frames["middleware_set"])
    );
    let get = encode_query(&mut encoder).unwrap();
    assert_eq!(get.as_slice(), bytes(&frames["wired_get"]));
    for (name, matches_intent) in [
        ("wired_baseline_reply", false),
        ("synthetic_edited_reply", true),
        ("synthetic_other_row_reply", false),
        ("synthetic_wrong_active_reply", false),
    ] {
        let wire = bytes(&frames[name]);
        let bank = decode_observation(decode_reply(&wire, &get).unwrap()).unwrap();
        assert_eq!(
            intent.verify_readback(&bank).is_ok(),
            matches_intent,
            "{name}"
        );
    }
}

#[test]
fn proximity_sensor_getters_match_the_wired_capture_and_check_echoed_selectors() {
    for (query, expected, outgoing, incoming) in [
        (
            Query::ProximitySensorList {},
            Response::ProximitySensorList {
                reported_total: 1,
                sensor_id: 4,
            },
            "0004000000020b8000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008900",
            "000204000000020b8001040000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008c00",
        ),
        (
            Query::ProximitySensorState {},
            Response::ProximitySensorState { raw: 0 },
            "0005000000030b8300040000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008f00",
            "000205000000030b8300040000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008f00",
        ),
        (
            Query::ProximitySensorConfiguration {},
            Response::ProximitySensorConfiguration { parameters: [0; 8] },
            "00050000000a0b8500040000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008000",
            "0002050000000a0b8500040000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000008000",
        ),
    ] {
        let captured_request = bytes(outgoing);
        let mut encoder = Protocol25Encoder::default();
        for _ in 0..captured_request[1] {
            Command::FirmwareVersion.encode(&mut encoder).unwrap();
        }
        assert!(is_wired_only(query));
        let command = Command::from(query);
        let request = command.encode(&mut encoder).unwrap();
        assert_eq!(request.as_slice(), captured_request);
        let response = bytes(incoming);
        let reply = decode_reply(&response, &request).unwrap();
        let decoded = command
            .decode(decode_reply(&response, &request).unwrap())
            .unwrap();
        assert!(query.matches_response(&decoded));
        assert_eq!(decoded, expected);
        if query != (Query::ProximitySensorList {}) {
            let mut foreign_sensor = reply.payload.to_vec();
            foreign_sensor[1] = 5;
            assert_eq!(
                command.decode(Reply {
                    payload: &foreign_sensor,
                    ..reply
                }),
                Err(Error::SelectorMismatch)
            );
        }
    }
}

#[test]
fn receiver_link_read_replays_the_observed_report_and_is_receiver_only() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/naga-receiver-link.json")).unwrap();
    let mut request = bytes(fixture["request"].as_str().unwrap());
    let mut reply = bytes(fixture["response"].as_str().unwrap());
    let query = Query::ReceiverLink {};
    let command = Command::from(query);
    let frame = command.encode(&mut Protocol25Encoder::default()).unwrap();
    request[1] = frame[1];
    reply[2] = frame[1];
    assert_eq!(frame.as_slice(), request);
    let v = command
        .decode(decode_reply(&reply, &frame).unwrap())
        .unwrap();
    assert_eq!(v, Response::ReceiverLink { raw: 0 });
    assert!(query.matches_response(&v));
    assert!(query.supports_usb_product(RECEIVER_PRODUCT_ID));
    assert!(!query.supports_usb_product(WIRED_PRODUCT_ID));
    assert!(!query.supports_usb_product(0x008a));
    assert_eq!(
        decode("receiver_link", &[1]),
        Response::ReceiverLink { raw: 1 }
    );
    assert_eq!(
        decode("receiver_link", &[200]),
        Response::ReceiverLink { raw: 200 }
    );
    assert_eq!(
        command.decode(Reply {
            status: CommandStatus::Success,
            payload: &[0, 0]
        }),
        Err(Error::PayloadLength {
            expected: 1,
            actual: 2
        })
    );
}
