use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError},
    mousemat25::{
        MouseMatProtocol,
        activation::{DeviceMode, ModeReplyError, ModeRequest, encode_catalogue_exit},
    },
    protocol25::CommandStatus,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct CapturedProduct {
    product: u16,
    activation: Vec<CapturedActivation>,
    exit_packets: Vec<Vec<u8>>,
}

#[derive(Deserialize)]
struct CapturedActivation {
    initial_mode: u8,
    requests: Vec<Vec<u8>>,
    inert_read_payload: Vec<u8>,
}

fn fixture() -> Vec<CapturedProduct> {
    serde_json::from_str(include_str!("fixtures/mousemat-activation.json")).unwrap()
}

// The original JS replay substituted an inert read payload. Wrap it in a
// correlated test response to exercise the Rust parser, not firmware behaviour.
fn synthetic_reply(request: &ModeRequest, status: u8, payload: &[u8]) -> [u8; 90] {
    let mut reply = *request.body();
    reply[0] = status;
    reply[5] = payload.len() as u8;
    reply[8..88].fill(0);
    reply[8..8 + payload.len()].copy_from_slice(payload);
    reply[88] = reply[2..88].iter().fold(0, |sum, byte| sum ^ byte);
    reply
}

#[test]
fn recovered_mode_read_and_activation_packets_match_every_catalogue_mat() {
    let rows = fixture();
    assert_eq!(
        rows.iter().map(|row| row.product).collect::<Vec<_>>(),
        [3072, 3073, 3074, 3076, 3077, 3078, 3080]
    );
    for row in rows {
        let protocol = MouseMatProtocol::for_catalogue_product(row.product).unwrap();
        assert_eq!(row.activation.len(), 2);
        for run in row.activation {
            let mut encoder = Protocol25Encoder::default();
            let request = ModeRequest::encode(&mut encoder).unwrap();
            let mode = request
                .decode(&synthetic_reply(&request, 2, &run.inert_read_payload))
                .unwrap();
            assert_eq!(mode.mode, run.initial_mode);
            let mut actual = vec![*request.body()];
            actual.extend(protocol.encode_activation(mode, &mut encoder).unwrap());
            assert_eq!(actual.len(), if run.initial_mode == 3 { 2 } else { 3 });
            assert_eq!(
                actual.iter().map(|body| body.to_vec()).collect::<Vec<_>>(),
                run.requests
            );
        }
    }
}

#[test]
fn original_default_exit_builder_matches_the_six_admitted_classes() {
    for row in fixture() {
        let mut encoder = Protocol25Encoder::default();
        // The original exit replay starts its packet counter at 8.
        for _ in 0..8 {
            ModeRequest::encode(&mut encoder).unwrap();
        }
        let packets = encode_catalogue_exit(row.product, &mut encoder).unwrap();
        if row.product == 3072 {
            assert!(packets.is_none());
            assert!(row.exit_packets.is_empty());
            assert_eq!(ModeRequest::encode(&mut encoder).unwrap().body()[1], 8);
        } else {
            let packets = packets.unwrap();
            assert_eq!(
                packets.iter().map(|body| body.to_vec()).collect::<Vec<_>>(),
                row.exit_packets
            );
            assert_eq!(packets[1][10], if row.product == 3077 { 4 } else { 3 });
        }
    }
    assert!(
        encode_catalogue_exit(3075, &mut Protocol25Encoder::default())
            .unwrap()
            .is_none()
    );
}

#[test]
fn mode_reply_requires_a_correlated_success_with_two_payload_bytes() {
    let request = ModeRequest::encode(&mut Protocol25Encoder::default()).unwrap();
    let reply = synthetic_reply(&request, 2, &[3, 7]);
    let mut prefixed = vec![0];
    prefixed.extend(reply);
    assert_eq!(
        request.decode(&prefixed),
        Ok(DeviceMode {
            mode: 3,
            parameter: 7
        })
    );
    // The original setter compares the mode field alone.
    let packets = MouseMatProtocol::Chroma
        .encode_activation(
            request.decode(&prefixed).unwrap(),
            &mut Protocol25Encoder::default(),
        )
        .unwrap();
    assert_eq!(packets.len(), 1);
    assert_eq!(
        request.decode(&synthetic_reply(&request, 1, &[3, 0])),
        Err(ModeReplyError::DeviceStatus(CommandStatus::Busy))
    );
    assert_eq!(
        request.decode(&synthetic_reply(&request, 2, &[3])),
        Err(ModeReplyError::PayloadLength(1))
    );
    let mut uncorrelated = reply;
    uncorrelated[1] = 9;
    assert_eq!(
        request.decode(&uncorrelated),
        Err(ModeReplyError::Frame(ReplyError::Correlation))
    );
    let mut corrupt = reply;
    corrupt[8] ^= 1;
    assert_eq!(
        request.decode(&corrupt),
        Err(ModeReplyError::Frame(ReplyError::Checksum))
    );
}
