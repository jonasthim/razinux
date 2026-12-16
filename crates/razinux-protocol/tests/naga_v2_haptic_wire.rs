use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError},
    haptic_wheel25::{Direction, Error, Generator, Metadata, Observation, Preset, Request, Table},
    protocol25::CommandStatus,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Trace<'a> {
    name: &'a str,
    identify: &'a str,
    #[serde(borrow)]
    exchanges: Vec<Exchange<'a>>,
}

#[derive(Deserialize)]
struct Exchange<'a> {
    name: &'a str,
    args: Vec<Value>,
    request: &'a str,
    reply: &'a str,
}

fn frame(hex: &str) -> [u8; 90] {
    assert_eq!(hex.len(), 180);
    std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
}

fn unsigned(value: &Value) -> u64 {
    value
        .as_u64()
        .unwrap_or_else(|| u64::from(value.as_bool().unwrap()))
}

fn byte(value: &Value) -> u8 {
    unsigned(value).try_into().unwrap()
}

fn short(value: &Value) -> u16 {
    unsigned(value).try_into().unwrap()
}

fn float(value: &Value) -> f32 {
    value.as_f64().unwrap() as f32
}

fn direction(steps: &Value, tension: &Value, data: &Value) -> Direction {
    Direction {
        steps: byte(steps),
        tension: byte(tension),
        coordinates: [
            "firstControlPoint",
            "secondControlPoint",
            "thirdControlPoint",
            "forthControlPoint",
            "fifthControlPoint",
        ]
        .map(|key| [byte(&data[key][0]), byte(&data[key][1])]),
    }
}

fn table(value: &Value) -> Table {
    match byte(value) {
        1 => Table::Clockwise,
        2 => Table::CounterClockwise,
        3 => Table::Velocity,
        _ => panic!("Invalid table in captured call"),
    }
}

fn check_exchange(
    exchange: Exchange<'_>,
    encoder: &mut Protocol25Encoder,
) -> Result<Observation, Error> {
    let args = &exchange.args;
    let verify = |command: Request<'_>, encoder: &mut Protocol25Encoder| {
        let request = command.encode(encoder).unwrap();
        assert_eq!(
            request,
            frame(exchange.request),
            "{} {:?}",
            exchange.name,
            args
        );
        command.decode(&request, &frame(exchange.reply))
    };
    match exchange.name {
        "getHapticScrollProfileActiveStage" => verify(Request::ReadActive(byte(&args[0])), encoder),
        "setHapticScrollProfileActiveStage" => verify(
            Request::SetActive {
                slot: byte(&args[0]),
                ordinal: byte(&args[1]),
            },
            encoder,
        ),
        "getHapticScrollStageInformation" => verify(Request::ReadOrder(byte(&args[0])), encoder),
        "setHapticScrollStageInformation" => {
            let presets: Vec<_> = args[3]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| Preset::try_from(byte(value)).unwrap())
                .collect();
            assert_eq!(presets.len(), usize::from(byte(&args[2])));
            verify(
                Request::SetOrder {
                    slot: byte(&args[0]),
                    active: byte(&args[1]),
                    presets: &presets,
                },
                encoder,
            )
        }
        "getHapticScrollGeneratorTableMaxPointCount" => verify(Request::ReadPointBudget, encoder),
        "getHapticScrollGeneratorCustomMetaData" => {
            verify(Request::ReadMetadata(byte(&args[0])), encoder)
        }
        "setHapticScrollGeneratorCustomMetaData" => {
            let data = &args[1];
            let metadata = Metadata {
                order: byte(&data["order"]),
                enabled: byte(&data["isActive"]) == 1,
                linked: byte(&data["isLink"]) == 1,
                up: direction(
                    &data["upScrollSteps"],
                    &data["upScrollTension"],
                    &data["upDirection"],
                ),
                down: direction(
                    &data["downScrollSteps"],
                    &data["downScrollTension"],
                    &data["downDirection"],
                ),
            };
            verify(
                Request::WriteMetadata {
                    slot: byte(&args[0]),
                    metadata: &metadata,
                },
                encoder,
            )
        }
        "getHapticScrollProfileGeneratorSetting" => verify(
            Request::ReadGenerator {
                slot: byte(&args[0]),
                stage: byte(&args[1]),
            },
            encoder,
        ),
        "setHapticScrollProfileGeneratorSetting" => {
            let generator = Generator {
                enabled: byte(&args[2]) == 1,
                alternate_current: byte(&args[3]),
                angles: [
                    float(&args[4]),
                    float(&args[5]),
                    float(&args[6]),
                    float(&args[7]),
                ],
                points: [short(&args[8]), short(&args[9]), short(&args[10])],
            };
            verify(
                Request::WriteGenerator {
                    slot: byte(&args[0]),
                    stage: byte(&args[1]),
                    generator: &generator,
                },
                encoder,
            )
        }
        "getHapticScrollProfileGeneratorTable" => verify(
            Request::ReadTable {
                slot: byte(&args[0]),
                stage: byte(&args[1]),
                table: table(&args[2]),
                offset: short(&args[3]),
                count: short(&args[4]),
            },
            encoder,
        ),
        "setHapticScrollProfileGeneratorTable" => {
            let points: Vec<_> = args[5]
                .as_array()
                .unwrap()
                .iter()
                .map(|point| [float(&point[0]), float(&point[1])])
                .collect();
            assert_eq!(points.len(), usize::from(short(&args[4])));
            verify(
                Request::WriteTable {
                    slot: byte(&args[0]),
                    stage: byte(&args[1]),
                    table: table(&args[2]),
                    offset: short(&args[3]),
                    points: &points,
                },
                encoder,
            )
        }
        name => panic!("Unexpected captured call {name}"),
    }
}

#[test]
fn haptic_wheel_matches_original_calls_and_reports() {
    let traces: Vec<Trace<'_>> =
        serde_json::from_str(include_str!("fixtures/naga-v2-pro-haptic-wire.json")).unwrap();
    assert_eq!(traces.len(), 8);
    for trace in traces {
        let mut encoder = Protocol25Encoder::default();
        assert_eq!(
            encoder.encode([2, 0, 0x81], &[], None).unwrap(),
            frame(trace.identify.strip_prefix("00").unwrap())
        );
        let observations = trace
            .exchanges
            .into_iter()
            .map(|exchange| check_exchange(exchange, &mut encoder))
            .collect::<Vec<_>>();
        assert_eq!(
            observations[..2],
            [
                Ok(Observation::Active(2)),
                Ok(Observation::PointBudget([128, 128, 8]))
            ]
        );
        let mut acks = 0;
        let mut metadata = None;
        let mut generator = None;
        let mut points = 0;
        let mut last_table = None;
        let mut final_order = None;
        let mut final_active = None;
        let mut errors = Vec::new();
        for observation in observations {
            match observation {
                Ok(Observation::Acknowledged) => acks += 1,
                Ok(Observation::Metadata(value)) => metadata = value,
                Ok(Observation::Generator(value)) => generator = Some(value),
                Ok(Observation::Table(batch)) => {
                    points += batch.len();
                    last_table = Some(batch);
                }
                Ok(Observation::Order { active, presets }) => final_order = Some((active, presets)),
                Ok(Observation::Active(ordinal)) => final_active = Some(ordinal),
                Err(error) => errors.push(error),
                Ok(Observation::PointBudget(_)) => {}
            }
        }
        match trace.name {
            "independent-custom" | "mirrored-custom" => {
                assert!(errors.is_empty());
                let wheel = metadata.unwrap();
                let generator = generator.unwrap();
                assert_eq!(wheel.linked, trace.name == "mirrored-custom");
                let (up, down) = if wheel.linked { (38, 38) } else { (48, 19) };
                assert_eq!(generator.points, [up, down, 3]);
                assert_eq!(points, usize::from(up + down + 3));
                assert_eq!(
                    last_table.unwrap(),
                    [[-720.0, 1.0], [0.0, 1.0], [720.0, 1.0]]
                );
                assert_eq!(
                    (wheel.up.coordinates[2][0], wheel.down.coordinates[2][0]),
                    if wheel.linked { (70, 30) } else { (50, 71) },
                );
                assert_eq!(acks, 2 + usize::from(up.div_ceil(8) + down.div_ceil(8) + 1));
            }
            "reordered-presets" | "custom-preset-in-list" => {
                use Preset::*;
                let expected = if trace.name == "reordered-presets" {
                    (5, vec![Standard, Fine, Adaptive, Smooth, Distinct])
                } else {
                    (6, vec![Standard, Distinct, Fine, Adaptive, Smooth, Custom])
                };
                assert_eq!(final_order, Some(expected));
                assert_eq!(
                    final_active,
                    Some(if trace.name == "reordered-presets" {
                        1
                    } else {
                        6
                    })
                );
                assert!(errors.is_empty());
            }
            "acknowledged-but-unchanged" => {
                assert!(acks > 2 && metadata.is_none() && generator.is_none() && points == 0);
                assert!(errors.is_empty());
            }
            "reject-generator-settings" => {
                assert_eq!(acks, 1);
                assert_eq!(errors, [Error::Status(CommandStatus::NotSupported)]);
            }
            "active-stage-already-selected" | "cancel-before-write" => {
                assert_eq!(acks, 0);
                assert!(errors.is_empty());
            }
            _ => panic!("Unexpected reference case"),
        }
    }
}

#[test]
fn haptic_wheel_refuses_invalid_requests_unrelated_or_truncated_replies() {
    let mut encoder = Protocol25Encoder::default();
    for request in [
        Request::ReadActive(0),
        Request::SetActive {
            slot: 1,
            ordinal: 7,
        },
        Request::SetOrder {
            slot: 1,
            active: 1,
            presets: &[Preset::Standard, Preset::Standard],
        },
        Request::ReadTable {
            slot: 1,
            stage: 6,
            table: Table::Velocity,
            offset: u16::MAX,
            count: 3,
        },
        Request::WriteTable {
            slot: 1,
            stage: 6,
            table: Table::Velocity,
            offset: 0,
            points: &[[f32::NAN, 0.0]],
        },
    ] {
        assert_eq!(request.encode(&mut encoder), Err(Error::Value));
    }
    let command = Request::ReadActive(1);
    let sent = command.encode(&mut encoder).unwrap();
    assert_eq!(sent[1], 0, "validation must not consume a transaction ID");
    let mut reply = sent;
    reply[0] = 2;
    reply[8] = 3;
    reply[9] = 2;
    reply[88] = reply[2..88].iter().fold(0, |crc, byte| crc ^ byte);
    assert_eq!(command.decode(&sent, &reply), Err(Error::Correspondence));
    reply[8] = 1;
    reply[88] = reply[2..88].iter().fold(0, |crc, byte| crc ^ byte);
    assert_eq!(command.decode(&sent, &reply), Ok(Observation::Active(2)));
    let mut truncated = reply;
    truncated[5] = 1;
    truncated[88] = truncated[2..88].iter().fold(0, |crc, byte| crc ^ byte);
    assert_eq!(
        command.decode(&sent, &truncated),
        Err(Error::InvalidPayload)
    );
    reply[1] = 1;
    assert_eq!(
        command.decode(&sent, &reply),
        Err(Error::Frame(ReplyError::Correlation))
    );
}
