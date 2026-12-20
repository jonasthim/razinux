use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError, decode_reply},
    naga_pro::{Command, PollingRate, Response},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Trace<'a> {
    product: u16,
    constructor: &'a str,
    interface: u8,
    connection_probe: &'a str,
    exchanges: [Exchange<'a>; 3],
}

#[derive(Deserialize)]
struct Exchange<'a> {
    request: &'a str,
    response: &'a str,
}

fn frame(hex: &str) -> [u8; 90] {
    assert_eq!(hex.len(), 180);
    std::array::from_fn(|index| u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap())
}

#[test]
fn recovered_receiver_routes_use_distinct_polling_selectors_and_shared_dpi_getters() {
    // Original middleware queries and synthetic bridge replies. See
    // docs/research/hyperspeed-receiver-routes.md for the replay boundaries.
    let traces: [Trace<'_>; 3] =
        serde_json::from_str(include_str!("fixtures/hyperspeed-receiver-wire.json")).unwrap();
    for (trace, (product, constructor)) in traces.into_iter().zip([
        (180, "rzDevice25DualLinkMouse"),
        (148, "rzDevice25DualLinkMouse"),
        (224, "rzDevice25"),
    ]) {
        assert_eq!(
            (trace.product, trace.constructor, trace.interface),
            (product, constructor, 0)
        );
        let mut encoder = Protocol25Encoder::default();
        let probe = trace.connection_probe.strip_prefix("00").unwrap();
        assert_eq!(
            Command::FirmwareVersion.encode(&mut encoder).unwrap(),
            frame(probe)
        );
        let polling = if product == 180 {
            Command::ProfilePolling { profile_id: 1 }
        } else {
            Command::Polling
        };
        for (index, (exchange, command)) in trace
            .exchanges
            .into_iter()
            .zip([polling, Command::Dpi { class_id: 1 }, Command::NormalStages])
            .enumerate()
        {
            let request = command.encode(&mut encoder).unwrap();
            assert_eq!(
                request,
                frame(exchange.request),
                "product {product}, command {index}"
            );
            let mut unrelated = frame(exchange.response);
            unrelated[1] += 1;
            assert_eq!(
                decode_reply(&unrelated, &request),
                Err(ReplyError::Correlation)
            );
            let response = frame(exchange.response);
            let decoded = command
                .decode(decode_reply(&response, &request).unwrap())
                .unwrap();
            match (index, decoded) {
                (
                    0,
                    Response::ProfilePolling {
                        profile_id: 1,
                        rate: PollingRate::Hz500,
                    },
                ) if product == 180 => {}
                (
                    0,
                    Response::Polling {
                        rate: PollingRate::Hz500,
                    },
                ) if product != 180 => {}
                (
                    1,
                    Response::Dpi {
                        class_id: 1,
                        x: 1600,
                        y: 1600,
                        z: 0,
                    },
                ) => {}
                (2, Response::NormalStages { bank }) => {
                    assert_eq!((bank.class_id, bank.active_stage), (1, 1));
                    assert_eq!(
                        bank.stages
                            .iter()
                            .map(|row| [row.id as u16, row.x, row.y, row.z])
                            .collect::<Vec<_>>(),
                        [[1, 800, 800, 0], [2, 1600, 1600, 0]]
                    );
                }
                _ => panic!("Unexpected reference decode for product {product}, command {index}"),
            }
        }
    }
}
