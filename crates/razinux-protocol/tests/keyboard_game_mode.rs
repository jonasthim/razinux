use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError},
    keyboard25::game_mode::{Combination, Command, Response, ResponseError, Selection},
    protocol25::CommandStatus,
};
use serde::Deserialize;
use std::num::NonZeroU8;

#[derive(Deserialize)]
struct Reference {
    frame: Vec<u8>,
    response: Vec<u8>,
}

fn inert_reply(request: [u8; 90], status: u8, payload: &[u8]) -> [u8; 91] {
    let mut reply = [0; 91];
    reply[1..].copy_from_slice(&request);
    reply[1] = status;
    reply[6] = payload.len() as u8;
    reply[9..89].fill(0);
    reply[9..9 + payload.len()].copy_from_slice(payload);
    reply[89] = reply[3..89].iter().fold(0, |sum, byte| sum ^ byte);
    reply
}

#[test]
fn current_741_original_packet_method_frames_and_decoded_values_match() {
    let reference: Vec<Reference> = serde_json::from_slice(include_bytes!(
        "fixtures/huntsman-741-game-mode-reference.json"
    ))
    .unwrap();
    let slot = NonZeroU8::new(1).unwrap();
    let initial = Selection {
        mode: 5,
        extended: Some(129),
    };
    let combinations = [
        Combination::new(2, [19, 34]).unwrap(),
        Combination::new(0, [0, 0]).unwrap(),
        Combination::new(2, [127, 36]).unwrap(),
    ];
    let updated = initial.with_combination_flags([true, false, true]).unwrap();
    assert_eq!(updated.extended, Some(139));
    let basic = Selection {
        mode: 5,
        extended: None,
    };
    let cases = [
        (Command::GetSelection { slot }, Response::Selection(initial)),
        (
            Command::GetCombinations { slot },
            Response::Combinations(combinations),
        ),
        (
            Command::SetCombinations { slot, combinations },
            Response::Combinations(combinations),
        ),
        (
            Command::SetSelection {
                slot,
                selection: updated,
            },
            Response::Selection(updated),
        ),
        (
            Command::SetSelection {
                slot,
                selection: basic,
            },
            Response::Selection(basic),
        ),
    ];
    assert_eq!(reference.len(), cases.len());
    let mut encoder = Protocol25Encoder::default();
    for (row, (command, expected)) in reference.into_iter().zip(cases) {
        let request = command.encode(&mut encoder).unwrap();
        assert_eq!(request.as_slice(), row.frame);
        assert_eq!(
            command.decode(&request, &inert_reply(request, 2, &row.response)),
            Ok(expected)
        );
    }
}

#[test]
fn game_mode_reply_requires_correlated_report_status_slot_and_valid_count() {
    let slot = NonZeroU8::new(1).unwrap();
    let command = Command::GetCombinations { slot };
    let mut encoder = Protocol25Encoder::default();
    let request = command.encode(&mut encoder).unwrap();
    let valid = [1, 2, 19, 34, 0, 0, 0, 2, 127, 36];
    let bad_slot = [2, 2, 19, 34, 0, 0, 0, 2, 127, 36];
    let bad_count = [1, 3, 19, 34, 0, 0, 0, 2, 127, 36];
    assert_eq!(
        command.decode(&request, &inert_reply(request, 2, &bad_slot)),
        Err(ResponseError::UnexpectedSlot(2))
    );
    assert_eq!(
        command.decode(&request, &inert_reply(request, 2, &bad_count)),
        Err(ResponseError::InvalidKeyCount(3))
    );
    assert_eq!(
        command.decode(&request, &inert_reply(request, 2, &valid[..9])),
        Err(ResponseError::PayloadLength(9))
    );
    assert_eq!(
        command.decode(&request, &inert_reply(request, 3, &valid)),
        Err(ResponseError::DeviceStatus(CommandStatus::Failed))
    );
    let stale = Command::GetCombinations { slot }
        .encode(&mut encoder)
        .unwrap();
    assert_eq!(
        command.decode(&request, &inert_reply(stale, 2, &valid)),
        Err(ResponseError::Frame(ReplyError::Correlation))
    );
    let selection = Command::GetSelection { slot };
    assert_eq!(
        selection.decode(&request, &inert_reply(request, 2, &valid)),
        Err(ResponseError::Frame(ReplyError::Correlation))
    );
    assert!(Combination::new(3, [0, 0]).is_none());
}
