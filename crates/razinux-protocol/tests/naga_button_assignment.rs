use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply, decode_reply},
    naga_pro::{
        AssignmentLayer, ButtonAssignmentReport, Command, Error, NagaButton, Query,
        RECEIVER_PRODUCT_ID, Response, WIRED_PRODUCT_ID,
    },
    protocol25::CommandStatus,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Capture {
    request: String,
    reply: String,
}

fn bytes(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    (0..hex.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(&hex[start..start + 2], 16).unwrap())
        .collect()
}

#[test]
fn getters_preserve_button_identity_and_both_layer_fields() {
    for (fixture, buttons, product, first_sequence) in [
        (
            include_str!("fixtures/naga-wired-wheel-assignment.json"),
            &[NagaButton::WheelClick][..],
            WIRED_PRODUCT_ID,
            7,
        ),
        (
            include_str!("fixtures/naga-wired-top-button-assignments.json"),
            &NagaButton::TOP[..],
            WIRED_PRODUCT_ID,
            7,
        ),
        (
            include_str!("fixtures/naga-wired-six-key-assignments.json"),
            &NagaButton::SIX_KEY_SIDE[..],
            WIRED_PRODUCT_ID,
            7,
        ),
        (
            include_str!("fixtures/naga-wired-twelve-key-assignments.json"),
            &[&NagaButton::TOP[..], &NagaButton::TWELVE_KEY_SIDE[..]].concat()[..],
            WIRED_PRODUCT_ID,
            7,
        ),
        (
            include_str!("fixtures/naga-receiver-top-button-assignments.json"),
            &NagaButton::TOP[..],
            RECEIVER_PRODUCT_ID,
            8,
        ),
    ] {
        check_capture(fixture, buttons, product, first_sequence);
    }
}

fn check_capture(fixture: &str, buttons: &[NagaButton], product: u16, first_sequence: u8) {
    let capture: Vec<Capture> = serde_json::from_str(fixture).unwrap();
    let mut encoder = Protocol25Encoder::default();
    for _ in 0..first_sequence {
        Command::FirmwareVersion.encode(&mut encoder).unwrap();
    }
    let requests = [
        AssignmentLayer::Normal,
        AssignmentLayer::Hypershift,
        AssignmentLayer::Normal,
    ]
    .into_iter()
    .flat_map(|layer| buttons.iter().copied().map(move |button| (button, layer)));
    assert_eq!(capture.len(), requests.clone().count());
    for (sample, (button, layer)) in capture.iter().zip(requests) {
        let query = Query::SlotOneButtonAssignment { button, layer };
        assert!(query.supports_usb_product(product));
        assert!(!query.supports_usb_product(0x008a));
        let command = Command::from(query);
        let sent = command.encode(&mut encoder).unwrap();
        assert_eq!(sent.as_slice(), bytes(&sample.request));
        let answer = bytes(&sample.reply);
        let decoded = command
            .decode(decode_reply(&answer, &sent).unwrap())
            .unwrap();
        let reported_mode = u8::from(!matches!(button.selector(), 64..=69));
        let (function_id, data_size, data) = match button {
            NagaButton::Primary => (1, 1, [1, 0, 0, 0, 0]),
            NagaButton::Secondary => (1, 1, [2, 0, 0, 0, 0]),
            NagaButton::WheelClick => (1, 1, [3, 0, 0, 0, 0]),
            NagaButton::SensitivityUp => (6, 1, [1, 0, 0, 0, 0]),
            NagaButton::SensitivityDown => (6, 1, [2, 0, 0, 0, 0]),
            side if NagaButton::TWELVE_KEY_SIDE.contains(&side) => {
                assert!(!query.supports_usb_product(RECEIVER_PRODUCT_ID));
                let usage = match side.selector() {
                    64..=73 => side.selector() - 64 + 0x1e,
                    74 => 0x2d,
                    75 => 0x2e,
                    _ => unreachable!(),
                };
                (2, 2, [0, usage, 0, 0, 0])
            }
            side => {
                assert!(!query.supports_usb_product(RECEIVER_PRODUCT_ID));
                (2, 2, [0, side.selector() - 80 + 0x1e, 0, 0, 0])
            }
        };
        assert_eq!(
            decoded,
            Response::SlotOneButtonAssignment {
                button,
                requested_layer: layer,
                report: ButtonAssignmentReport {
                    reported_mode,
                    function_id,
                    data_size,
                    data,
                }
            }
        );
        let other_button = if button == NagaButton::Primary {
            NagaButton::Secondary
        } else {
            NagaButton::Primary
        };
        assert!(
            !Query::SlotOneButtonAssignment {
                button: other_button,
                layer,
            }
            .matches_response(&decoded)
        );
        let mut too_large = serde_json::to_value(decoded).unwrap();
        too_large["report"]["data_size"] = 6.into();
        assert!(!query.matches_response(&serde_json::from_value(too_large).unwrap()));
    }
}

#[test]
fn assignment_getter_rejects_bad_slot_button_and_length() {
    let command = Command::SlotOneButtonAssignment {
        button: NagaButton::WheelClick,
        layer: AssignmentLayer::Normal,
    };
    let measured = [1, 3, 1, 1, 1, 3, 0, 0, 0, 0];
    let decode = |payload: &[u8]| {
        command.decode(Reply {
            status: CommandStatus::Success,
            payload,
        })
    };
    let mut wrong_slot = measured;
    wrong_slot[0] = 2;
    let mut wrong_button = measured;
    wrong_button[1] = 2;
    let mut wrong_length = measured;
    wrong_length[4] = 6;
    assert_eq!(decode(&wrong_slot), Err(Error::SelectorMismatch));
    assert_eq!(decode(&wrong_button), Err(Error::SelectorMismatch));
    assert_eq!(decode(&wrong_length), Err(Error::AssignmentDataSize(6)));
    assert_eq!(
        decode(&measured[..9]),
        Err(Error::PayloadLength {
            expected: 10,
            actual: 9
        })
    );
}
