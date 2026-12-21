use razinux_protocol::audio_valkyrie::{Command, EncodeError, ReplyError, Response, Route};
use serde::Deserialize;

#[derive(Deserialize)]
struct ReferenceRoute {
    route: String,
    cases: Vec<ReferenceCase>,
}

#[derive(Deserialize)]
struct ReferenceCase {
    operation: String,
    request: Vec<u8>,
    synthetic_reply: Vec<u8>,
}

#[test]
fn exact_reference_packets_for_sidetone_and_microphone_equalizer() {
    let routes: Vec<ReferenceRoute> = serde_json::from_str(include_str!(
        "fixtures/audio-valkyrie-microphone-reference.json"
    ))
    .unwrap();
    let gains = [0, 1, -1, 12, -12, 3, -3, 4, -4, 5];
    let cases = [
        (
            "getSidetone",
            Command::GetSidetone,
            Ok(Response::Sidetone(true)),
        ),
        (
            "setSidetone",
            Command::SetSidetone(true),
            Ok(Response::Acknowledged(1)),
        ),
        (
            "setSidetone",
            Command::SetSidetone(false),
            Ok(Response::Acknowledged(0)),
        ),
        (
            "getSidetoneVolume",
            Command::GetSidetoneVolume,
            Ok(Response::SidetoneVolume(73)),
        ),
        (
            "setSidetoneVolume",
            Command::SetSidetoneVolume(41),
            Ok(Response::Acknowledged(41)),
        ),
        (
            "getMicPresetEQIndex",
            Command::GetMicrophonePreset,
            Ok(Response::MicrophonePreset(34)),
        ),
        (
            "setMicPresetEQIndex",
            Command::SetMicrophonePreset(35),
            Ok(Response::Acknowledged(35)),
        ),
        (
            "getMicCustomerEQBand",
            Command::GetMicrophoneBands,
            Ok(Response::MicrophoneBands(gains)),
        ),
        (
            "setMicCustomerEQBand",
            Command::SetMicrophoneBands(gains),
            Ok(Response::Acknowledged(1)),
        ),
        (
            "getSidetoneVolume-busy",
            Command::GetSidetoneVolume,
            Err(ReplyError::DeviceStatus {
                status: 3,
                retry: true,
            }),
        ),
    ];
    assert_eq!(routes.len(), 3);
    for reference in routes {
        let route = match reference.route.as_str() {
            "wired" | "receiver-direct" => Route::Direct,
            "receiver-headset" => Route::ReceiverHeadset,
            _ => panic!("unknown reference route"),
        };
        assert_eq!(reference.cases.len(), cases.len());
        for (reference, (operation, command, decoded)) in reference.cases.iter().zip(cases) {
            assert_eq!(reference.operation, operation);
            assert_eq!(command.encode(route).unwrap().as_slice(), reference.request);
            assert_eq!(command.decode(&reference.synthetic_reply), decoded);
        }
    }
}

#[test]
fn invalid_requests_and_uncorrelated_responses_are_rejected() {
    assert_eq!(
        Command::SetMicrophonePreset(31).encode(Route::Direct),
        Err(EncodeError::InvalidPreset(31))
    );
    assert_eq!(
        Command::SetMicrophoneBands([i8::MIN; 10]).encode(Route::Direct),
        Err(EncodeError::InvalidBand(i8::MIN))
    );
    let routes: Vec<ReferenceRoute> = serde_json::from_str(include_str!(
        "fixtures/audio-valkyrie-microphone-reference.json"
    ))
    .unwrap();
    let report = &routes[0].cases[3].synthetic_reply;
    assert_eq!(
        Command::GetSidetoneVolume.decode(&report[..63]),
        Err(ReplyError::ReportLength(63))
    );
    for (offset, value, error) in [
        (0, 3, ReplyError::ReportId(3)),
        (2, 95, ReplyError::TransactionId(95)),
        (10, 0x18, ReplyError::Header([0x18, 1])),
        (11, 0, ReplyError::Header([0x19, 0])),
        (
            1,
            1,
            ReplyError::DeviceStatus {
                status: 1,
                retry: true,
            },
        ),
        (
            1,
            4,
            ReplyError::DeviceStatus {
                status: 4,
                retry: false,
            },
        ),
    ] {
        let mut malformed = report.clone();
        malformed[offset] = value;
        assert_eq!(Command::GetSidetoneVolume.decode(&malformed), Err(error));
    }
    let mut bands = routes[0].cases[7].synthetic_reply.clone();
    bands[13] = 128;
    assert_eq!(
        Command::GetMicrophoneBands.decode(&bands),
        Err(ReplyError::InvalidBand(128))
    );
    let mut sidetone = routes[0].cases[0].synthetic_reply.clone();
    sidetone[13] = 2;
    assert_eq!(
        Command::GetSidetone.decode(&sidetone),
        Err(ReplyError::InvalidSidetone(2))
    );
}

#[test]
fn exact_reference_game_chat_balance_packets() {
    let routes: Vec<ReferenceRoute> = serde_json::from_str(include_str!(
        "fixtures/audio-valkyrie-game-chat-reference.json"
    ))
    .unwrap();
    let cases = [
        (
            "getGameChatBalanceValue",
            Command::GetGameChatBalance,
            Ok(Response::GameChatBalance(10)),
        ),
        (
            "setGameChatBalanceValue",
            Command::SetGameChatBalance(0),
            Ok(Response::Acknowledged(0)),
        ),
        (
            "setGameChatBalanceValue",
            Command::SetGameChatBalance(20),
            Ok(Response::Acknowledged(20)),
        ),
        (
            "setGameChatBalanceValue",
            Command::SetGameChatBalance(7),
            Ok(Response::Acknowledged(7)),
        ),
        (
            "getGameChatBalanceValue-busy",
            Command::GetGameChatBalance,
            Err(ReplyError::DeviceStatus {
                status: 3,
                retry: true,
            }),
        ),
    ];
    for reference in &routes {
        let route = match reference.route.as_str() {
            "wired" | "receiver-direct" => Route::Direct,
            "receiver-headset" => Route::ReceiverHeadset,
            _ => panic!("unknown reference route"),
        };
        assert_eq!(reference.cases.len(), cases.len());
        for (reference, (operation, command, decoded)) in reference.cases.iter().zip(cases) {
            assert_eq!(reference.operation, operation);
            assert_eq!(command.encode(route).unwrap().as_slice(), reference.request);
            assert_eq!(command.decode(&reference.synthetic_reply), decoded);
        }
    }
    assert_eq!(
        Command::SetGameChatBalance(21).encode(Route::Direct),
        Err(EncodeError::InvalidGameChatBalance(21))
    );
    let mut invalid = routes[0].cases[0].synthetic_reply.clone();
    invalid[13] = 21;
    assert_eq!(
        Command::GetGameChatBalance.decode(&invalid),
        Err(ReplyError::InvalidGameChatBalance(21))
    );
}

#[test]
fn exact_reference_active_noise_cancellation_packets() {
    use razinux_protocol::audio_valkyrie::AncStatus;

    let routes: Vec<ReferenceRoute> =
        serde_json::from_str(include_str!("fixtures/audio-valkyrie-anc-reference.json")).unwrap();
    let cases = [
        (
            "getANCStatusAndLevel",
            Command::GetActiveNoiseCancellation,
            Ok(Response::ActiveNoiseCancellation {
                status: AncStatus::Off,
                level: 1,
            }),
        ),
        (
            "getANCStatusAndLevel",
            Command::GetActiveNoiseCancellation,
            Ok(Response::ActiveNoiseCancellation {
                status: AncStatus::On,
                level: 4,
            }),
        ),
        (
            "getANCStatusAndLevel",
            Command::GetActiveNoiseCancellation,
            Ok(Response::ActiveNoiseCancellation {
                status: AncStatus::Ambient,
                level: 3,
            }),
        ),
        (
            "setANCStatusAndLevel",
            Command::SetActiveNoiseCancellation {
                status: AncStatus::Off,
                level: 4,
            },
            Ok(Response::AncAcknowledged([0, 4])),
        ),
        (
            "setANCStatusAndLevel",
            Command::SetActiveNoiseCancellation {
                status: AncStatus::On,
                level: 1,
            },
            Ok(Response::AncAcknowledged([1, 1])),
        ),
        (
            "setANCStatusAndLevel",
            Command::SetActiveNoiseCancellation {
                status: AncStatus::On,
                level: 4,
            },
            Ok(Response::AncAcknowledged([1, 4])),
        ),
        (
            "setANCStatusAndLevel",
            Command::SetActiveNoiseCancellation {
                status: AncStatus::Ambient,
                level: 3,
            },
            Ok(Response::AncAcknowledged([80, 3])),
        ),
        (
            "getANCStatusAndLevel-busy",
            Command::GetActiveNoiseCancellation,
            Err(ReplyError::DeviceStatus {
                status: 3,
                retry: true,
            }),
        ),
    ];
    assert_eq!(routes.len(), 3);
    for reference in &routes {
        let route = match reference.route.as_str() {
            "wired" | "receiver-direct" => Route::Direct,
            "receiver-headset" => Route::ReceiverHeadset,
            _ => panic!("unknown reference route"),
        };
        assert_eq!(reference.cases.len(), cases.len());
        for (reference, (operation, command, decoded)) in reference.cases.iter().zip(cases) {
            assert_eq!(reference.operation, operation);
            assert_eq!(command.encode(route).unwrap().as_slice(), reference.request);
            assert_eq!(command.decode(&reference.synthetic_reply), decoded);
        }
    }

    for level in [0, 5, 255] {
        assert_eq!(
            Command::SetActiveNoiseCancellation {
                status: AncStatus::On,
                level
            }
            .encode(Route::Direct),
            Err(EncodeError::InvalidAncLevel(level))
        );
    }
    let mut report = routes[0].cases[0].synthetic_reply.clone();
    report[13] = 2;
    assert_eq!(
        Command::GetActiveNoiseCancellation.decode(&report),
        Err(ReplyError::InvalidAncStatus(2))
    );
}
