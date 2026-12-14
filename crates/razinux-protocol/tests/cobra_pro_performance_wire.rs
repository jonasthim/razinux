use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError, decode_reply},
    naga_pro::stages,
    protocol25::CommandStatus,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Trace<'a> {
    transport: &'a str,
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
fn shared_frame_codec_matches_cobra_pro_reference_reads() {
    // Requests came from the pinned Synapse 4 middleware. Replies came from
    // the offline bridge fixture in docs/research/mouse-family-routing.md.
    let traces: [Trace<'_>; 3] =
        serde_json::from_str(include_str!("fixtures/cobra-pro-performance-wire.json")).unwrap();
    let cases = [
        ("wired", 0x8e, 2),
        ("standard.receiver", 0x8e, 8),
        ("dock.receiver", 0xc0, 2),
    ];
    for (trace, (transport, polling_command, rate_code)) in traces.into_iter().zip(cases) {
        assert_eq!(trace.transport, transport);
        let mut encoder = Protocol25Encoder::default();
        assert_eq!(
            encoder.encode([2, 0, 0x81], &[], None).unwrap(),
            frame(trace.connection_probe),
            "{transport}"
        );
        let cases: [([u8; 3], &[u8]); 3] = [
            ([2, 0, polling_command], &[3, rate_code]),
            ([7, 4, 0x85], &[3, 6, 64, 3, 32, 0, 0]),
            (
                [80, 4, 0x86],
                &[3, 1, 2, 1, 3, 32, 3, 32, 0, 0, 2, 6, 64, 3, 32, 0, 0],
            ),
        ];
        for (exchange, (header, expected)) in trace.exchanges.into_iter().zip(cases) {
            let request = encoder.encode(header, &[3], None).unwrap();
            assert_eq!(request, frame(exchange.request), "{transport}");
            let response = frame(exchange.response);
            let reply = decode_reply(&response, &request).unwrap();
            assert_eq!(reply.status, CommandStatus::Success);
            assert_eq!(reply.payload, expected);

            let mut unrelated = response;
            unrelated[1] = request[1] + 1;
            assert_eq!(
                decode_reply(&unrelated, &request),
                Err(ReplyError::Correlation)
            );
            if header == [80, 4, 0x86] {
                assert_eq!(
                    stages::decode_observation(reply),
                    Err(stages::Error::Class(3))
                );
            }
        }
    }
}
