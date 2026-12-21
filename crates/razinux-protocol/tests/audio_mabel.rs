use razinux_protocol::audio_mabel::{
    ChargingStatus, Command, EncodeError, ReplyError, ReportError, Response, Route, SpeakerPreset,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct ReferenceRoute {
    product: u16,
    route: String,
    commands: Vec<ReferenceCase>,
    busy: BusyReply,
}

#[derive(Deserialize)]
struct ReferenceCase {
    operation: String,
    args: Vec<Value>,
    request: Vec<u8>,
    synthetic_reply: Vec<u8>,
    parsed_data: Vec<u8>,
    decoded: Value,
    decoded_db: Option<[i8; 10]>,
}

#[derive(Deserialize)]
struct BusyReply {
    reply: Vec<u8>,
    retry: bool,
}

fn reference() -> Vec<ReferenceRoute> {
    serde_json::from_str(include_str!("fixtures/audio-mabel-sidetone-reference.json")).unwrap()
}

#[test]
fn exact_sidetone_packets_for_both_mabel_routes_and_every_percentage() {
    let routes = reference();
    assert_eq!(routes.len(), 2);
    for row in routes {
        let route = match (row.product, row.route.as_str()) {
            (1395, "wired") => Route::Direct,
            (1396, "receiver-headset") => Route::ReceiverHeadset,
            _ => panic!("unexpected reference route"),
        };
        assert_eq!(row.commands.len(), 121);
        for case in row.commands {
            let raw = case.parsed_data[0];
            let (command, decoded) = match case.operation.as_str() {
                "getSidetone" => (
                    Command::GetSidetone,
                    Response::Sidetone(case.decoded["status"].as_u64().unwrap() == 1),
                ),
                "setSidetone" => (
                    Command::SetSidetone(case.args[0].as_bool().unwrap()),
                    Response::Acknowledged(raw),
                ),
                "getSidetoneVolume" => (
                    Command::GetSidetoneVolume,
                    Response::SidetoneVolume {
                        raw,
                        percent: u8::try_from(case.decoded["level"].as_u64().unwrap()).unwrap(),
                    },
                ),
                "setSidetoneVolume" => (
                    Command::SetSidetoneVolume(
                        u8::try_from(case.args[0].as_u64().unwrap()).unwrap(),
                    ),
                    Response::Acknowledged(raw),
                ),
                _ => panic!("unknown reference command"),
            };
            assert_eq!(command.encode(route).unwrap().as_slice(), case.request);
            assert_eq!(command.decode(&case.synthetic_reply), Ok(decoded));
        }
        assert!(row.busy.retry);
        assert_eq!(
            Command::GetSidetone.decode(&row.busy.reply),
            Err(ReplyError::Report(ReportError::DeviceStatus {
                status: 3,
                retry: true,
            })),
        );
    }
}

#[test]
fn invalid_user_and_firmware_levels_are_rejected() {
    assert_eq!(
        Command::SetSidetoneVolume(101).encode(Route::Direct),
        Err(EncodeError::InvalidPercentage(101)),
    );
    let routes = reference();
    let mut invalid = routes[0].commands[0].synthetic_reply.clone();
    invalid[13] = 2;
    assert_eq!(
        Command::GetSidetone.decode(&invalid),
        Err(ReplyError::InvalidSidetone(2)),
    );
    let mut invalid = routes[0].commands[4].synthetic_reply.clone();
    invalid[13] = 16;
    assert_eq!(
        Command::GetSidetoneVolume.decode(&invalid),
        Err(ReplyError::InvalidHardwareLevel(16)),
    );
    invalid[2] = 95;
    assert_eq!(
        Command::GetSidetoneVolume.decode(&invalid),
        Err(ReplyError::Report(ReportError::TransactionId(95))),
    );
}

#[test]
fn exact_speaker_equaliser_packets_for_both_mabel_routes() {
    let routes: Vec<ReferenceRoute> = serde_json::from_str(include_str!(
        "fixtures/audio-mabel-speaker-eq-reference.json"
    ))
    .unwrap();
    let preset = |index| match index {
        0 => SpeakerPreset::Default,
        7 => SpeakerPreset::Game,
        8 => SpeakerPreset::Music,
        9 => SpeakerPreset::Movie,
        255 => SpeakerPreset::Custom,
        _ => panic!("unknown reference preset"),
    };
    assert_eq!(routes.len(), 2);
    for row in routes {
        let route = match (row.product, row.route.as_str()) {
            (1395, "wired") => Route::Direct,
            (1396, "receiver-headset") => Route::ReceiverHeadset,
            _ => panic!("unexpected reference route"),
        };
        assert_eq!(row.commands.len(), 20);
        for case in row.commands {
            let raw = case.parsed_data[0];
            let (command, decoded) = match case.operation.as_str() {
                "getPresetEQIndex" => (
                    Command::GetSpeakerPreset,
                    Response::SpeakerPreset(preset(raw)),
                ),
                "setPresetEQIndex" => (
                    Command::SetSpeakerPreset(preset(case.args[0].as_u64().unwrap() as u8)),
                    Response::Acknowledged(raw),
                ),
                "getSpeakerPresetEQStatus" => (
                    Command::GetSpeakerEqEnabled,
                    Response::SpeakerEqEnabled(raw != 0),
                ),
                "setSpeakerPresetEQStatus" => (
                    Command::SetSpeakerEqEnabled(case.args[0].as_bool().unwrap()),
                    Response::Acknowledged(raw),
                ),
                "getSpeakerPresetEQGroup" => {
                    (Command::GetSpeakerGroup, Response::SpeakerGroup(raw))
                }
                "setSpeakerPresetEQGroup" => (
                    Command::SetSpeakerGroup(case.args[0].as_u64().unwrap() as u8),
                    Response::Acknowledged(raw),
                ),
                "getCustomerEQBand" => (
                    Command::GetSpeakerBands,
                    Response::SpeakerBands(case.decoded_db.unwrap()),
                ),
                "setCustomerEQBand" => {
                    let bands: [i8; 10] = case.args[0]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|band| band["level"].as_i64().unwrap() as i8)
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap();
                    (Command::SetSpeakerBands(bands), Response::Acknowledged(raw))
                }
                _ => panic!("unknown reference command"),
            };
            assert_eq!(command.encode(route).unwrap().as_slice(), case.request);
            assert_eq!(command.decode(&case.synthetic_reply), Ok(decoded));
        }
        assert!(row.busy.retry);
        assert_eq!(
            Command::GetSpeakerPreset.decode(&row.busy.reply),
            Err(ReplyError::Report(ReportError::DeviceStatus {
                status: 3,
                retry: true
            }))
        );
    }
    assert_eq!(
        Command::SetSpeakerGroup(2).encode(Route::Direct),
        Err(EncodeError::InvalidGroup(2))
    );
    assert_eq!(
        Command::SetSpeakerBands([7; 10]).encode(Route::Direct),
        Err(EncodeError::InvalidGain(7))
    );
}

#[test]
fn exact_brightness_packets_for_every_raw_and_percentage_value() {
    let routes: Vec<ReferenceRoute> = serde_json::from_str(include_str!(
        "fixtures/audio-mabel-brightness-reference.json"
    ))
    .unwrap();
    assert_eq!(routes.len(), 2);
    for row in routes {
        let route = match (row.product, row.route.as_str()) {
            (1395, "wired") => Route::Direct,
            (1396, "receiver-headset") => Route::ReceiverHeadset,
            _ => panic!("unexpected reference route"),
        };
        assert_eq!(row.commands.len(), 357);
        for case in row.commands {
            let raw = case.parsed_data[0];
            let (command, decoded) = match case.operation.as_str() {
                "getChromaBrightness" => (
                    Command::GetBrightness,
                    Response::Brightness {
                        raw,
                        percent: u8::try_from(case.decoded["brightness"].as_u64().unwrap())
                            .unwrap(),
                    },
                ),
                "setChromaBrightness" => (
                    Command::SetBrightness(case.args[0].as_u64().unwrap() as u8),
                    Response::Acknowledged(raw),
                ),
                _ => panic!("unknown reference command"),
            };
            assert_eq!(command.encode(route).unwrap().as_slice(), case.request);
            assert_eq!(command.decode(&case.synthetic_reply), Ok(decoded));
        }
        assert!(row.busy.retry);
        assert_eq!(
            Command::GetBrightness.decode(&row.busy.reply),
            Err(ReplyError::Report(ReportError::DeviceStatus {
                status: 3,
                retry: true
            }))
        );
    }
    assert_eq!(
        Command::SetBrightness(101).encode(Route::Direct),
        Err(EncodeError::InvalidPercentage(101))
    );
}

#[test]
fn exact_chroma_single_row_frames_without_a_reply() {
    use razinux_protocol::audio_mabel::encode_chroma_row;
    #[derive(Deserialize)]
    struct FrameRoute {
        product: u16,
        route: String,
        commands: Vec<FrameCase>,
    }
    #[derive(Deserialize)]
    struct FrameCase {
        colors: Vec<[u8; 3]>,
        request: Vec<u8>,
    }
    let routes: Vec<FrameRoute> = serde_json::from_str(include_str!(
        "fixtures/audio-mabel-chroma-frame-reference.json"
    ))
    .unwrap();
    assert_eq!(routes.len(), 2);
    for row in routes {
        let route = match (row.product, row.route.as_str()) {
            (1395, "wired") => Route::Direct,
            (1396, "receiver-headset") => Route::ReceiverHeadset,
            _ => panic!("unexpected reference route"),
        };
        assert_eq!(row.commands.len(), 11);
        for case in row.commands {
            assert_eq!(
                encode_chroma_row(route, &case.colors).unwrap().as_slice(),
                case.request
            );
        }
    }
    assert_eq!(
        encode_chroma_row(Route::Direct, &[]),
        Err(EncodeError::InvalidPixelCount(0))
    );
    assert_eq!(
        encode_chroma_row(Route::Direct, &[[0; 3]; 7]),
        Err(EncodeError::InvalidPixelCount(7))
    );
}

#[test]
fn exact_battery_and_charging_packets_for_both_mabel_routes() {
    let routes: Vec<ReferenceRoute> = serde_json::from_str(include_str!(
        "fixtures/audio-mabel-battery-status-reference.json"
    ))
    .unwrap();
    assert_eq!(routes.len(), 2);
    for row in routes {
        let route = match (row.product, row.route.as_str()) {
            (1395, "wired") => Route::Direct,
            (1396, "receiver-headset") => Route::ReceiverHeadset,
            _ => panic!("unexpected reference route"),
        };
        assert_eq!(row.commands.len(), 512);
        for case in row.commands {
            let raw = case.parsed_data[0];
            let (command, decoded) = match case.operation.as_str() {
                "getBatteryStatus" => {
                    assert_eq!(case.decoded["level"].as_u64(), Some(u64::from(raw)));
                    (Command::GetBatteryStatus, Response::BatteryLevel(raw))
                }
                "getChargingStatus" => {
                    assert_eq!(
                        case.decoded["chargingStatus"].as_u64(),
                        Some(u64::from(raw))
                    );
                    let status = match case.decoded["chargingStatusEnum"].as_str() {
                        Some("NotCharging") => ChargingStatus::NotCharging,
                        Some("Charging") => ChargingStatus::Charging,
                        Some("ChargingFailed") => ChargingStatus::ChargingFailed,
                        None => ChargingStatus::Unknown(raw),
                        other => panic!("unrecognised reference status {other:?}"),
                    };
                    (Command::GetChargingStatus, Response::ChargingStatus(status))
                }
                other => panic!("unknown reference command {other}"),
            };
            assert_eq!(command.encode(route).unwrap().as_slice(), case.request);
            assert_eq!(command.decode(&case.synthetic_reply), Ok(decoded));
        }
        assert!(row.busy.retry);
        assert_eq!(
            Command::GetBatteryStatus.decode(&row.busy.reply),
            Err(ReplyError::Report(ReportError::DeviceStatus {
                status: 3,
                retry: true
            }))
        );
    }
}
