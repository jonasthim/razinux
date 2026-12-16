use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError},
    haptic_wheel25::{
        CompiledCustomMode, Curve, Direction, Error, Generator, Metadata, Observation, Preset,
        Request, Table,
    },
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
        "getHapticScrollBrowserModeEnable" => verify(Request::ReadBrowserMode, encoder),
        "setHapticScrollBrowserModeEnable" => {
            verify(Request::SetBrowserMode(byte(&args[0]) != 0), encoder)
        }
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
                Ok(Observation::BrowserMode(_) | Observation::Acceleration(_)) => {
                    panic!("Unexpected scrolling preference exchange")
                }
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

#[derive(Deserialize)]
struct CurveInput {
    steps: u8,
    tension: u8,
    coordinates: [[f64; 2]; 5],
}

impl From<CurveInput> for Curve {
    fn from(value: CurveInput) -> Self {
        Self {
            steps: value.steps,
            tension: value.tension,
            coordinates: value.coordinates,
        }
    }
}

#[derive(Deserialize)]
struct CurveCase<'a> {
    label: &'a str,
    linked: bool,
    up: CurveInput,
    down: CurveInput,
    projected: [[[u8; 2]; 5]; 2],
    angles: [u32; 4],
    tables: [Vec<[u32; 2]>; 3],
}

const TABLE_ORDER: [Table; 3] = [Table::Clockwise, Table::CounterClockwise, Table::Velocity];

#[test]
fn haptic_curve_compiler_reproduces_original_float32_bits() {
    let cases: Vec<CurveCase<'_>> =
        serde_json::from_str(include_str!("fixtures/naga-v2-pro-haptic-curves.json")).unwrap();
    assert_eq!(cases.len(), 19);
    for case in cases {
        let up: Curve = case.up.into();
        let down: Curve = case.down.into();
        let compiled = CompiledCustomMode::compile(up, down, case.linked).unwrap();
        let metadata = compiled.metadata();
        assert_eq!(
            (metadata.order, metadata.enabled, metadata.linked),
            (6, true, case.linked)
        );
        assert_eq!(
            (metadata.up.steps, metadata.up.tension),
            (up.steps, up.tension)
        );
        assert_eq!(
            (metadata.down.steps, metadata.down.tension),
            (down.steps, down.tension)
        );
        assert_eq!(
            [metadata.up.coordinates, metadata.down.coordinates],
            case.projected,
            "{}",
            case.label
        );
        let generator = compiled.generator();
        assert!(generator.enabled && generator.alternate_current == 1);
        assert_eq!(
            generator.angles.map(f32::to_bits),
            case.angles,
            "{}",
            case.label
        );
        for (index, table) in TABLE_ORDER.into_iter().enumerate() {
            let actual: Vec<_> = compiled
                .table(table)
                .iter()
                .map(|pair| pair.map(f32::to_bits))
                .collect();
            assert_eq!(usize::from(generator.points[index]), actual.len());
            assert_eq!(actual, case.tables[index], "{} {table:?}", case.label);
        }
    }
}

#[test]
fn compiled_curve_upload_matches_the_captured_write_sequence() {
    let traces: Vec<Trace<'_>> =
        serde_json::from_str(include_str!("fixtures/naga-v2-pro-haptic-wire.json")).unwrap();
    let cases: Vec<CurveCase<'_>> =
        serde_json::from_str(include_str!("fixtures/naga-v2-pro-haptic-curves.json")).unwrap();
    for case in cases.into_iter().take(2) {
        let trace = traces
            .iter()
            .find(|trace| trace.name == case.label)
            .unwrap();
        let compiled =
            CompiledCustomMode::compile(case.up.into(), case.down.into(), case.linked).unwrap();
        let slot = if case.linked { 3 } else { 1 };
        let stage = 6;
        let mut writes = vec![
            Request::WriteMetadata {
                slot,
                metadata: compiled.metadata(),
            },
            Request::WriteGenerator {
                slot,
                stage,
                generator: compiled.generator(),
            },
        ];
        for table in TABLE_ORDER {
            for (index, points) in compiled.table(table).chunks(8).enumerate() {
                writes.push(Request::WriteTable {
                    slot,
                    stage,
                    table,
                    offset: (index * 8).try_into().unwrap(),
                    points,
                });
            }
        }

        let mut encoder = Protocol25Encoder::default();
        encoder.encode([2, 0, 0x81], &[], None).unwrap();
        let mut writes = writes.into_iter();
        for exchange in &trace.exchanges {
            let expected = frame(exchange.request);
            match expected[7] {
                0x80 => Request::ReadActive(slot).encode(&mut encoder).unwrap(),
                0x85 => Request::ReadPointBudget.encode(&mut encoder).unwrap(),
                0x09 | 0x03 | 0x04 => {
                    assert_eq!(
                        writes.next().unwrap().encode(&mut encoder).unwrap(),
                        expected,
                        "{}",
                        case.label
                    );
                    continue;
                }
                _ => break, // Readback follows the upload in these two traces.
            };
        }
        assert!(writes.next().is_none());
    }
}

#[test]
fn haptic_curve_compiler_rejects_an_invalid_direction() {
    let valid = Curve {
        steps: 8,
        tension: 100,
        coordinates: [[0.0, 330.0]; 5],
    };
    for bad in [
        Curve { steps: 7, ..valid },
        Curve { steps: 97, ..valid },
        Curve {
            tension: 101,
            ..valid
        },
        Curve {
            coordinates: [[f64::NAN, 330.0]; 5],
            ..valid
        },
        Curve {
            coordinates: [[0.0, f64::INFINITY]; 5],
            ..valid
        },
        Curve {
            coordinates: [[520.01, 330.0]; 5],
            ..valid
        },
        Curve {
            coordinates: [[0.0, -0.01]; 5],
            ..valid
        },
    ] {
        assert_eq!(
            CompiledCustomMode::compile(valid, bad, false),
            Err(Error::Value)
        );
        assert_eq!(
            CompiledCustomMode::compile(bad, valid, true),
            Err(Error::Value)
        );
    }
}

#[derive(Deserialize)]
struct BrowserTrace<'a> {
    name: &'a str,
    identify: &'a str,
    #[serde(borrow)]
    reports: Vec<WheelReport<'a>>,
    #[serde(borrow)]
    verification: Option<WheelReport<'a>>,
}

#[derive(Deserialize)]
struct WheelReport<'a> {
    request: &'a str,
    reply: &'a str,
}

#[test]
fn haptic_browser_mode_matches_original_requests_and_reads_after_an_ack() {
    let traces: Vec<BrowserTrace<'_>> =
        serde_json::from_str(include_str!("fixtures/naga-v2-pro-browser-mode.json")).unwrap();
    assert_eq!(traces.len(), 15);
    for trace in traces {
        let mut encoder = Protocol25Encoder::default();
        assert_eq!(
            encoder.encode([2, 0, 0x81], &[], None).unwrap(),
            frame(trace.identify.strip_prefix("00").unwrap())
        );
        let mut observed = Vec::new();
        for report in trace.reports.into_iter().chain(trace.verification) {
            let expected = frame(report.request);
            let request = match expected[7] {
                0x88 => Request::ReadBrowserMode,
                0x08 => Request::SetBrowserMode(expected[8] != 0),
                other => panic!("Unexpected browser command {other:#04x}"),
            };
            let sent = request.encode(&mut encoder).unwrap();
            assert_eq!(sent, expected, "{}", trace.name);
            observed.push(request.decode(&sent, &frame(report.reply)));
        }
        use Observation::{Acknowledged, BrowserMode};
        let expected = match trace.name {
            "already-active" | "nonzero-report-is-enabled" => vec![Ok(BrowserMode(true))],
            "enter-high-resolution" | "regular-resolution" | "listed-path-spaces-removed" => {
                vec![Ok(BrowserMode(false)), Ok(Acknowledged)]
            }
            "leave-high-resolution"
            | "leave-keeps-other-scroll-count"
            | "disabling-saves-and-clears"
            | "foreground-name-spaces-preserved" => vec![Ok(BrowserMode(true)), Ok(Acknowledged)],
            "report-refused-after-host-setting" => vec![
                Ok(BrowserMode(false)),
                Err(Error::Status(CommandStatus::NotSupported)),
            ],
            "acknowledged-without-storing" => vec![
                Ok(BrowserMode(false)),
                Ok(Acknowledged),
                Ok(BrowserMode(false)),
            ],
            "disabled-suppresses-focus"
            | "enabling-saves-without-writing"
            | "host-setting-refused"
            | "cancelled-before-worker" => Vec::new(),
            other => panic!("Unexpected browser mode trace {other}"),
        };
        assert_eq!(observed, expected, "{}", trace.name);
    }
}

#[test]
fn haptic_wheel_matches_the_receiver_report_sequence_through_transaction_wrap() {
    let trace: Trace<'_> =
        serde_json::from_str(include_str!("fixtures/naga-v2-pro-receiver-wheel.json")).unwrap();
    assert_eq!(trace.name, "ordinary-receiver");
    assert_eq!(trace.exchanges.len(), 33);
    let mut encoder = Protocol25Encoder::default();
    assert_eq!(
        encoder.encode([2, 0, 0x81], &[], None).unwrap(),
        frame(trace.identify.strip_prefix("00").unwrap())
    );
    let observations = trace
        .exchanges
        .into_iter()
        .map(|exchange| check_exchange(exchange, &mut encoder))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        observations[27],
        Observation::Table(vec![[-720.0, 1.0], [0.0, 1.0], [720.0, 1.0]])
    );
    assert_eq!(
        observations[28..],
        [
            Observation::BrowserMode(false),
            Observation::Acknowledged,
            Observation::BrowserMode(false),
            Observation::Acknowledged,
            Observation::BrowserMode(false),
        ]
    );
}

#[derive(Deserialize)]
struct ModeTrace<'a> {
    name: &'a str,
    slot: u8,
    #[serde(borrow)]
    before: [WheelReport<'a>; 2],
    #[serde(borrow)]
    writes: Vec<WheelReport<'a>>,
    #[serde(borrow)]
    after: [WheelReport<'a>; 2],
}

fn mode_traces() -> Vec<ModeTrace<'static>> {
    serde_json::from_str(include_str!("fixtures/naga-v2-pro-wheel-mode-apply.json")).unwrap()
}

fn replay_report(sent: &[u8; 90], exchange: &WheelReport<'_>) -> [u8; 91] {
    let mut expected = frame(exchange.request);
    // The Rust transaction owns its counter across preflight, writes and readback.
    expected[1] = sent[1];
    assert_eq!(*sent, expected);
    let mut reply = [0; 91];
    reply[1..].copy_from_slice(&frame(exchange.reply));
    reply[2] = sent[1];
    reply
}

#[test]
fn haptic_mode_edits_match_setters_and_require_independent_readback() {
    use Preset::{Adaptive, Distinct, Fine, Smooth, Standard};
    use razinux_protocol::haptic_wheel25::{
        ModeApplyError, ModeExchangeError, ModeObservation, Modes,
    };
    use std::convert::Infallible;

    let traces = mode_traces();
    assert_eq!(traces.len(), 7);
    for trace in traces {
        let mut encoder = Protocol25Encoder::default();
        let mut initial = trace.before.iter();
        let baseline = ModeObservation::read_with_transport(trace.slot, &mut encoder, |sent| {
            Ok::<_, Infallible>(replay_report(sent, initial.next().unwrap()))
        })
        .unwrap();
        assert!(initial.next().is_none());
        let target = if trace.name.starts_with("reorder") {
            Modes::new(Distinct, vec![Standard, Fine, Adaptive, Smooth, Distinct]).unwrap()
        } else {
            Modes::new(Fine, baseline.modes().presets().to_vec()).unwrap()
        };
        let needs_readback = !trace.writes.is_empty() && !trace.name.ends_with("refused");
        let mut wire = trace
            .before
            .iter()
            .chain(&trace.writes)
            .chain(trace.after.iter().take(2 * usize::from(needs_readback)));
        let result = baseline.apply_with_transport(&target, &mut encoder, |sent| {
            Ok::<_, Infallible>(replay_report(sent, wire.next().unwrap()))
        });
        assert!(wire.next().is_none(), "Unconsumed report in {}", trace.name);
        match trace.name {
            "select-preset" | "reorder" | "already-selected-with-cached-ordinal" => {
                let observed = result.unwrap();
                assert_eq!(observed.slot(), trace.slot);
                assert_eq!(*observed.modes(), target);
            }
            "select-ack-without-change" | "reorder-ack-without-change" => {
                assert_eq!(result, Err(ModeApplyError::ReadbackMismatch(baseline)));
            }
            "select-refused" | "reorder-refused" => {
                assert_eq!(
                    result,
                    Err(ModeApplyError::WriteUnconfirmed(
                        ModeExchangeError::Protocol(Error::Status(CommandStatus::NotSupported))
                    ))
                );
            }
            other => panic!("Unexpected mode trace {other}"),
        }
    }
}

#[test]
fn haptic_mode_edit_refuses_a_stale_rotation_even_when_active_preset_matches() {
    use razinux_protocol::haptic_wheel25::{ModeApplyError, ModeObservation, Modes};
    use std::convert::Infallible;

    let traces = mode_traces();
    let trace = traces.iter().find(|trace| trace.name == "reorder").unwrap();
    let mut encoder = Protocol25Encoder::default();
    let mut initial = trace.before.iter();
    let baseline = ModeObservation::read_with_transport(trace.slot, &mut encoder, |sent| {
        Ok::<_, Infallible>(replay_report(sent, initial.next().unwrap()))
    })
    .unwrap();
    let target = Modes::new(Preset::Fine, baseline.modes().presets().to_vec()).unwrap();
    let mut updated = trace.after.iter();
    let result = baseline.apply_with_transport(&target, &mut encoder, |sent| {
        Ok::<_, Infallible>(replay_report(sent, updated.next().unwrap()))
    });
    let Err(ModeApplyError::BaselineChanged(observed)) = result else {
        panic!("Expected an updated rotation with zero writes, got {result:?}");
    };
    assert!(updated.next().is_none());
    assert_eq!(observed.modes().active(), baseline.modes().active());
    assert_ne!(observed.modes().presets(), baseline.modes().presets());
}

#[derive(Deserialize)]
struct CustomTrace<'a> {
    name: &'a str,
    slot: u8,
    curve: usize,
    #[serde(borrow)]
    before: Vec<WheelReport<'a>>,
    #[serde(borrow)]
    writes: Vec<WheelReport<'a>>,
    #[serde(borrow)]
    after: Vec<WheelReport<'a>>,
}

fn custom_traces() -> Vec<CustomTrace<'static>> {
    serde_json::from_str(include_str!("fixtures/naga-v2-pro-custom-wheel-apply.json")).unwrap()
}

fn target_curve(index: usize) -> CompiledCustomMode {
    let cases: Vec<CurveCase<'_>> =
        serde_json::from_str(include_str!("fixtures/naga-v2-pro-haptic-curves.json")).unwrap();
    let case = cases.into_iter().nth(index).unwrap();
    CompiledCustomMode::compile(case.up.into(), case.down.into(), case.linked).unwrap()
}

#[test]
fn haptic_custom_apply_checks_capacity_and_verifies_each_table() {
    use razinux_protocol::haptic_wheel25::{
        CustomApplyError, CustomExchangeError, CustomField, CustomObservation, CustomWrite,
        TableLimit,
    };
    use std::convert::Infallible;

    let traces = custom_traces();
    assert_eq!(traces.len(), 8);
    for trace in traces {
        let target = target_curve(trace.curve);
        let mut encoder = Protocol25Encoder::default();
        let mut initial = trace.before.iter();
        let baseline = CustomObservation::read_with_transport(trace.slot, &mut encoder, |sent| {
            Ok::<_, Infallible>(replay_report(sent, initial.next().unwrap()))
        })
        .unwrap();
        assert!(initial.next().is_none());

        // The vendor starts writing even if its reported capacity is too small
        // or the desired curve already matches. Razinux checks both before SET.
        let skip_write = matches!(
            trace.name,
            "already-matches" | "budget-refuses-last-clockwise-chunk"
        );
        let mut wire = trace
            .before
            .iter()
            .chain(
                trace
                    .writes
                    .iter()
                    .take(if skip_write { 0 } else { trace.writes.len() }),
            )
            .chain(trace.after.iter().take(
                if skip_write || trace.name == "settings-refused-after-metadata" {
                    0
                } else {
                    trace.after.len()
                },
            ));
        let result = baseline.apply_with_transport(&target, &mut encoder, |sent| {
            Ok::<_, Infallible>(replay_report(sent, wire.next().unwrap()))
        });
        assert!(wire.next().is_none(), "Unconsumed report in {}", trace.name);
        match trace.name {
            "replace-existing" | "install-into-empty" | "already-matches" => {
                let observed = result.unwrap();
                assert_eq!(observed.slot(), trace.slot);
                assert_eq!(observed.metadata(), Some(target.metadata()));
                assert_eq!(observed.generator(), Some(target.generator()));
                for table in TABLE_ORDER {
                    assert_eq!(observed.table(table), Some(target.table(table)));
                }
            }
            "acknowledged-without-change" => {
                assert!(matches!(
                    result,
                    Err(CustomApplyError::ReadbackMismatch {
                        field: CustomField::Metadata,
                        ..
                    })
                ));
            }
            "stale-counter-clockwise-tail" | "one-bit-readback-change" => {
                assert!(matches!(
                    result,
                    Err(CustomApplyError::ReadbackMismatch {
                        field: CustomField::Table(Table::CounterClockwise),
                        ..
                    })
                ));
            }
            "settings-refused-after-metadata" => assert_eq!(
                result,
                Err(CustomApplyError::WriteUnconfirmed {
                    write: CustomWrite::Generator,
                    error: CustomExchangeError::Protocol(Error::Status(
                        CommandStatus::NotSupported
                    )),
                })
            ),
            "budget-refuses-last-clockwise-chunk" => assert_eq!(
                result,
                Err(CustomApplyError::TargetExceedsBudget(TableLimit {
                    table: Table::Clockwise,
                    points: 48,
                    capacity: 47,
                }))
            ),
            other => panic!("Unexpected custom trace {other}"),
        }
    }
}

#[test]
fn haptic_custom_apply_refuses_a_stale_baseline_with_one_changed_float_bit() {
    use razinux_protocol::haptic_wheel25::{CustomApplyError, CustomObservation};
    use std::convert::Infallible;

    let traces = custom_traces();
    let old = traces
        .iter()
        .find(|trace| trace.name == "already-matches")
        .unwrap();
    let changed = traces
        .iter()
        .find(|trace| trace.name == "one-bit-readback-change")
        .unwrap();
    assert_eq!(old.slot, changed.slot);

    let mut encoder = Protocol25Encoder::default();
    let mut initial = old.before.iter();
    let baseline = CustomObservation::read_with_transport(old.slot, &mut encoder, |sent| {
        Ok::<_, Infallible>(replay_report(sent, initial.next().unwrap()))
    })
    .unwrap();
    assert!(initial.next().is_none());

    let mut current = changed.after.iter();
    let result = baseline.apply_with_transport(&target_curve(1), &mut encoder, |sent| {
        Ok::<_, Infallible>(replay_report(sent, current.next().unwrap()))
    });
    let Err(CustomApplyError::BaselineChanged(observed)) = result else {
        panic!("Expected stale custom curve, got {result:?}");
    };
    assert!(current.next().is_none());
    assert_eq!(baseline.metadata(), observed.metadata());
    assert_eq!(baseline.generator(), observed.generator());
    assert_ne!(
        baseline.table(Table::CounterClockwise),
        observed.table(Table::CounterClockwise)
    );
}

#[derive(Deserialize)]
struct AccelerationTrace<'a> {
    name: &'a str,
    active_onboard: Option<u8>,
    enabled: bool,
    #[serde(borrow)]
    before: Vec<WheelReport<'a>>,
    #[serde(borrow)]
    writes: Vec<WheelReport<'a>>,
    #[serde(borrow)]
    after: Vec<WheelReport<'a>>,
}

fn acceleration_traces() -> Vec<AccelerationTrace<'static>> {
    serde_json::from_str(include_str!("fixtures/naga-v2-pro-wheel-acceleration.json")).unwrap()
}

#[test]
fn scroll_acceleration_codec_matches_the_reference_and_correlates_slot_and_state() {
    let traces = acceleration_traces();
    assert_eq!(traces.len(), 10);
    for trace in traces {
        let mut encoder = Protocol25Encoder::default();
        for exchange in trace.before.iter().chain(&trace.writes).chain(&trace.after) {
            let [command, slot, value] = frame(exchange.request)[7..10].try_into().unwrap();
            let request = match command {
                0x96 => Request::ReadAcceleration(slot),
                0x16 => Request::SetAcceleration {
                    slot,
                    enabled: value != 0,
                },
                _ => panic!("Invalid acceleration command in {}", trace.name),
            };
            let sent = request.encode(&mut encoder).unwrap();
            let reply = replay_report(&sent, exchange);
            let expected = match (command, trace.name, slot) {
                (0x16, "refuse-second-slot", 3) => Err(Error::Status(CommandStatus::NotSupported)),
                (0x16, _, _) => Ok(Observation::Acknowledged),
                (0x96, "wrong-readback-slot", 3) => Err(Error::Correspondence),
                (0x96, "noncanonical-state", 3) => Err(Error::InvalidPayload),
                (0x96, _, _) => Ok(Observation::Acceleration(reply[10] == 1)),
                _ => unreachable!(),
            };
            assert_eq!(request.decode(&sent, &reply), expected, "{}", trace.name);
        }
    }
}

#[test]
fn scroll_acceleration_requires_fresh_readback_from_each_distinct_slot() {
    use razinux_protocol::haptic_wheel25::{
        AccelerationApplyError as ApplyError, AccelerationExchangeError as ExchangeError,
        AccelerationObservation as State,
    };
    use std::convert::Infallible;

    let traces = acceleration_traces();
    let separated = traces
        .iter()
        .find(|row| row.name == "ack-but-stale")
        .unwrap();
    let mut encoder = Protocol25Encoder::default();
    let mut reject_unexpected = |_: &[u8; 90]| -> Result<[u8; 91], Infallible> {
        panic!("Unexpected report for invalid slot")
    };
    assert_eq!(
        State::read_with_transport(Some(6), &mut encoder, &mut reject_unexpected),
        Err(ExchangeError::InvalidSlot(6))
    );
    for trace in &traces {
        let malformed = match trace.name {
            "wrong-readback-slot" => Some(Error::Correspondence),
            "noncanonical-state" => Some(Error::InvalidPayload),
            _ => None,
        };
        let before = if malformed.is_some() {
            &separated.before
        } else {
            &trace.before
        };
        let mut initial = before.iter();
        let initial_state =
            State::read_with_transport(trace.active_onboard, &mut encoder, |sent| {
                Ok::<_, Infallible>(replay_report(sent, initial.next().unwrap()))
            })
            .unwrap();
        assert!(initial.next().is_none());

        let writes_expected = !matches!(trace.name, "cancelled" | "already-enabled");
        let valid_after = if writes_expected && trace.name != "refuse-second-slot" {
            trace.after.as_slice()
        } else {
            &[]
        };
        if trace.name == "cancelled" {
            assert!(trace.writes.is_empty());
            continue;
        }
        let mut wire = before
            .iter()
            .chain(trace.writes.iter().filter(|_| writes_expected))
            .chain(valid_after);
        let result = initial_state.apply_with_transport(trace.enabled, &mut encoder, |sent| {
            Ok::<_, Infallible>(replay_report(sent, wire.next().unwrap()))
        });
        assert!(wire.next().is_none(), "Unconsumed report in {}", trace.name);
        match (trace.name, malformed) {
            (_, Some(error)) => assert_eq!(
                result,
                Err(ApplyError::ReadbackUnconfirmed(ExchangeError::Protocol {
                    slot: 3,
                    error
                }))
            ),
            ("refuse-second-slot", None) => assert_eq!(
                result,
                Err(ApplyError::WriteUnconfirmed(ExchangeError::Protocol {
                    slot: 3,
                    error: Error::Status(CommandStatus::NotSupported),
                }))
            ),
            ("ack-but-stale", None) => {
                let Err(ApplyError::ReadbackMismatch(observed)) = result else {
                    panic!("Expected a partial update, got {result:?}");
                };
                assert_eq!(observed.states(), &[(1, true), (3, false)]);
            }
            _ => {
                let observed = result.unwrap();
                let expected = if trace.active_onboard == Some(3) {
                    vec![(1, trace.enabled), (3, trace.enabled)]
                } else {
                    vec![(1, trace.enabled)]
                };
                assert_eq!(observed.states(), expected);
            }
        }
    }

    let mut reports = separated.before.iter();
    let baseline = State::read_with_transport(Some(3), &mut encoder, |sent| {
        Ok::<_, Infallible>(replay_report(sent, reports.next().unwrap()))
    })
    .unwrap();
    let mut reports = separated.after.iter();
    let result = baseline.apply_with_transport(true, &mut encoder, |sent| {
        Ok::<_, Infallible>(replay_report(sent, reports.next().unwrap()))
    });
    let Err(ApplyError::BaselineChanged(observed)) = result else {
        panic!("Expected a changed baseline without any writes, got {result:?}");
    };
    assert_eq!(observed.states(), &[(1, true), (3, false)]);
    assert!(reports.next().is_none());

    let applied = traces
        .iter()
        .find(|row| row.name == "already-enabled")
        .unwrap();
    let mut reports = separated
        .after
        .iter()
        .chain(separated.writes.iter().skip(1))
        .chain(&applied.after);
    let updated = observed
        .apply_with_transport(true, &mut encoder, |sent| {
            Ok::<_, Infallible>(replay_report(sent, reports.next().unwrap()))
        })
        .unwrap();
    assert_eq!(updated.states(), &[(1, true), (3, true)]);
    assert!(reports.next().is_none());
}

#[test]
fn browser_mode_transitions_verify_fresh_global_device_state() {
    use razinux_protocol::haptic_wheel25::{
        BrowserModeApplyError as ApplyError, BrowserModeExchangeError as ExchangeError,
        BrowserModeObservation as State,
    };
    use std::convert::Infallible;

    #[derive(Deserialize)]
    struct Trace<'a> {
        name: &'a str,
        desired: bool,
        #[serde(borrow)]
        before: WheelReport<'a>,
        #[serde(borrow)]
        write: Option<WheelReport<'a>>,
        #[serde(borrow)]
        after: Option<WheelReport<'a>>,
    }

    let traces: Vec<Trace<'_>> =
        serde_json::from_str(include_str!("fixtures/naga-v2-pro-browser-apply.json")).unwrap();
    assert_eq!(traces.len(), 6);
    let mut encoder = Protocol25Encoder::default();
    for trace in &traces {
        let baseline = State::read_with_transport(&mut encoder, |sent| {
            Ok::<_, Infallible>(replay_report(sent, &trace.before))
        })
        .unwrap();
        let mut wire = std::iter::once(&trace.before)
            .chain(&trace.write)
            .chain(&trace.after);
        let result = baseline.apply_with_transport(trace.desired, &mut encoder, |sent| {
            Ok::<_, Infallible>(replay_report(sent, wire.next().unwrap()))
        });
        assert!(wire.next().is_none(), "Unconsumed report in {}", trace.name);
        match trace.name {
            "report-refused-after-host-setting" => assert_eq!(
                result,
                Err(ApplyError::WriteUnconfirmed(ExchangeError::Protocol(
                    Error::Status(CommandStatus::NotSupported)
                )))
            ),
            "acknowledged-without-storing" => {
                assert_eq!(result, Err(ApplyError::ReadbackMismatch(baseline)));
            }
            _ => assert_eq!(result.unwrap().enabled(), trace.desired),
        }
    }

    let enter = traces
        .iter()
        .find(|row| row.name == "enter-high-resolution")
        .unwrap();
    let baseline = State::read_with_transport(&mut encoder, |sent| {
        Ok::<_, Infallible>(replay_report(sent, &enter.before))
    })
    .unwrap();
    let after = enter.after.as_ref().unwrap();
    let mut replies = std::iter::once(after);
    let result = baseline.apply_with_transport(true, &mut encoder, |sent| {
        Ok::<_, Infallible>(replay_report(sent, replies.next().unwrap()))
    });
    let Err(ApplyError::BaselineChanged(observed)) = result else {
        panic!("Expected a changed global flag with zero writes, got {result:?}");
    };
    assert!(observed.enabled());
    assert!(replies.next().is_none());

    let mut replies = [&enter.before, enter.write.as_ref().unwrap()].into_iter();
    let result = baseline.apply_with_transport(true, &mut encoder, |sent| {
        replies
            .next()
            .map(|report| replay_report(sent, report))
            .ok_or("read failed")
    });
    assert_eq!(
        result,
        Err(ApplyError::ReadbackUnconfirmed(ExchangeError::Transport(
            "read failed"
        )))
    );
}
