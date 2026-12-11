//! Measured Viper Mini USB interface 0, firmware 1.3. No hardware I/O.
use razinux_protocol::{
    frame25::{Protocol25Encoder, decode_reply},
    naga_pro::{Command, Query, Response, VIPER_MINI_PRODUCT_ID},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Getter {
    query: String,
    request: String,
    reply: String,
}

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
        .collect()
}

#[test]
fn viper_mini_matches_its_measured_getters_and_preserves_every_dpi_axis() {
    let captures: Vec<Getter> =
        serde_json::from_str(include_str!("fixtures/viper-mini-getters.json")).unwrap();
    let mut encoder = Protocol25Encoder::default();
    // The pinned Synapse bridge observed here sent the first getter with ID 1.
    encoder.encode([0, 0, 0], &[], None).unwrap();
    let decoded: Vec<_> = captures
        .iter()
        .map(|entry| {
            let query: Query =
                serde_json::from_value(serde_json::json!({"query":entry.query})).unwrap();
            assert!(query.supports_usb_product(VIPER_MINI_PRODUCT_ID));
            let command = Command::from(query);
            let request = command.encode(&mut encoder).unwrap();
            assert_eq!(request.as_slice(), bytes(&entry.request));
            let reply = bytes(&entry.reply);
            let response = command
                .decode(decode_reply(&reply, &request).unwrap())
                .unwrap();
            assert!(query.matches_response(&response));
            response
        })
        .collect();
    let [
        Response::Firmware { major: 1, minor: 3 },
        before @ Response::DeviceMode {
            mode: 0,
            parameter: 0,
        },
        Response::Polling { rate },
        Response::NormalStages { bank },
        after,
    ] = decoded.as_slice()
    else {
        panic!("Unexpected Viper Mini replies: {decoded:?}");
    };
    assert_eq!(rate.hertz(), 500);
    assert_eq!(before, after);
    assert_eq!(bank.class_id, 1);
    assert_eq!(bank.active_stage, 4);
    assert_eq!(
        bank.stages
            .iter()
            .map(|row| (row.id, row.x, row.y, row.z))
            .collect::<Vec<_>>(),
        [
            (1, 400, 400, 400),
            (2, 800, 800, 800),
            (3, 1600, 1600, 1600),
            (4, 3200, 3200, 3200),
            (5, 6400, 6400, 6400),
        ]
    );
    for query in [
        Query::ReceiverLink {},
        Query::BatteryLevel {},
        Query::ActiveProfile {},
        Query::ProfileCount {},
    ] {
        assert!(!query.supports_usb_product(VIPER_MINI_PRODUCT_ID));
    }
}
