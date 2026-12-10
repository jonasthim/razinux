use razinux_core::{
    macro_runtime::Recorder,
    workspace::{
        LinuxInputEvent as Event, LinuxInputFrame as Frame, LinuxInputSample as Sample,
        LinuxRelativeAxis as Axis, MAX_DURATION_US, MAX_INPUT_SAMPLES, Macro, MacroKey, MacroStep,
        RunMode, StepAction,
    },
};

fn sample(at_us: u64, event: Event) -> Sample {
    Sample { at_us, event }
}
fn rel(at_us: u64, axis: Axis, value: i32) -> Sample {
    sample(at_us, Event::Relative { axis, value })
}
fn key(at_us: u64, code: u16, down: bool) -> Sample {
    sample(at_us, Event::Key { code, down })
}
fn program(steps: Vec<MacroStep>) -> Macro {
    Macro {
        id: uuid::Uuid::new_v4(),
        name: "Frames".into(),
        steps,
        run: RunMode::Once,
        speed_pct: 100,
        keep_delays: true,
    }
}
fn step(report: u64, samples: Vec<Sample>) -> MacroStep {
    MacroStep {
        at_us: report,
        action: StepAction::LinuxInputFrame(Frame { samples }),
    }
}

#[test]
fn six_axes_and_ordered_mixed_events_roundtrip_without_conversion() {
    for (axis, code) in [
        (Axis::X, 0),
        (Axis::Y, 1),
        (Axis::Wheel, 8),
        (Axis::HWheel, 6),
        (Axis::WheelHighResolution, 11),
        (Axis::HWheelHighResolution, 12),
    ] {
        assert_eq!(axis.linux_code(), code);
        assert_eq!(Axis::from_linux_code(code), Some(axis));
    }
    assert_eq!(Axis::from_linux_code(3), None);
    let rows = vec![
        key(0, 272, true),
        rel(1, Axis::X, 7),
        rel(1, Axis::Y, -5),
        rel(2, Axis::Wheel, 1),
        rel(2, Axis::HWheel, -1),
        rel(2, Axis::WheelHighResolution, 15),
        rel(3, Axis::HWheelHighResolution, -40),
        key(3, 272, false),
    ];
    let value = program(vec![step(4, rows)]);
    value.validate().unwrap();
    let bytes = serde_json::to_vec(&value).unwrap();
    assert_eq!(serde_json::from_slice::<Macro>(&bytes).unwrap(), value);
}

#[test]
fn invalid_shapes_codes_times_and_empty_frames_are_rejected() {
    let value = step(1, vec![rel(0, Axis::X, 3)]);
    let positional = format!("[1,{}]", serde_json::to_string(&value.action).unwrap());
    assert!(serde_json::from_str::<MacroStep>(&positional).is_err());
    for json in [
        r#"{"samples":[],"extra":true}"#,
        r#"{"samples":[]}"#,
        r#"[[]]"#,
        r#"{"samples":[[0,{"kind":"key","code":30,"down":true}]]}"#,
        r#"{"samples":[{"at_us":0,"event":{"kind":"key","code":0,"down":true}}]}"#,
        r#"{"samples":[{"at_us":0,"event":{"kind":"relative","axis":"pixels","value":1}}]}"#,
        r#"{"samples":[{"at_us":0,"event":{"kind":"key","code":30,"down":1}}]}"#,
    ] {
        assert!(serde_json::from_str::<Frame>(json).is_err(), "{json}");
    }
    for steps in [
        vec![step(2, vec![rel(3, Axis::X, 1)])],
        vec![step(3, vec![rel(2, Axis::X, 1), rel(1, Axis::Y, 1)])],
        vec![
            step(3, vec![rel(1, Axis::X, 1)]),
            step(4, vec![rel(2, Axis::X, 1)]),
        ],
        vec![step(MAX_DURATION_US + 1, vec![rel(0, Axis::X, 1)])],
        vec![step(1, vec![key(0, 0x300, true)])],
        vec![step(1, vec![key(0, 30, false)])],
        vec![step(1, vec![key(0, 30, true), key(1, 30, true)])],
    ] {
        assert!(program(steps).validate().is_err());
    }
}

#[test]
fn frame_and_total_sample_budgets_are_independent_of_step_count() {
    let wide = vec![rel(0, Axis::X, 1); 4096];
    program(vec![step(0, wide.clone())]).validate().unwrap();
    assert!(
        program(vec![step(0, vec![rel(0, Axis::X, 1); 4097])])
            .validate()
            .is_err()
    );
    let frames = MAX_INPUT_SAMPLES / 4096;
    let mut steps = vec![step(0, wide); frames];
    program(steps.clone()).validate().unwrap();
    steps.push(step(0, vec![rel(0, Axis::X, 1)]));
    assert!(program(steps).validate().is_err());
}

#[test]
fn native_recorder_keeps_reports_samples_signs_and_grouped_held_release() {
    let mut recorder = Recorder::new(100);
    let input = vec![
        key(110, 272, true),
        rel(111, Axis::X, 9),
        rel(111, Axis::X, -9),
        rel(112, Axis::WheelHighResolution, 15),
        rel(112, Axis::HWheelHighResolution, -40),
    ];
    recorder.push_linux_frame(&input, 120).unwrap();
    recorder
        .push_linux_frame(&[rel(130, Axis::X, 3), rel(130, Axis::X, 3)], 135)
        .unwrap();
    let result = recorder.finish(150).unwrap();
    assert_eq!(
        result,
        vec![
            step(
                10,
                vec![
                    key(0, 272, true),
                    rel(1, Axis::X, 9),
                    rel(1, Axis::X, -9),
                    rel(2, Axis::WheelHighResolution, 15),
                    rel(2, Axis::HWheelHighResolution, -40)
                ]
            ),
            step(25, vec![rel(20, Axis::X, 3), rel(20, Axis::X, 3)]),
            step(40, vec![key(40, 272, false)])
        ]
    );
    program(result).validate().unwrap();
    assert!(recorder.finish(151).is_err());
}

#[test]
fn ignored_edges_do_not_set_origin_or_destroy_relative_samples() {
    let mut r = Recorder::new(100);
    r.push_linux_frame(&[key(101, 30, false)], 102).unwrap();
    r.push_linux_frame(
        &[
            key(110, 30, true),
            key(110, 30, true),
            rel(111, Axis::Y, -4),
        ],
        115,
    )
    .unwrap();
    r.push_linux_frame(&[key(120, 30, false), key(120, 30, false)], 125)
        .unwrap();
    assert_eq!(
        r.finish(130).unwrap(),
        vec![
            step(5, vec![key(0, 30, true), rel(1, Axis::Y, -4)]),
            step(15, vec![key(10, 30, false)])
        ]
    );
}

#[test]
fn invalid_native_frame_is_transactional_and_modes_do_not_mix() {
    let mut r = Recorder::new(100);
    r.push_linux_frame(&[rel(110, Axis::X, 1)], 120).unwrap();
    let before = r.steps().to_vec();
    assert!(
        r.push_linux_frame(&[key(130, 30, true), rel(131, Axis::Y, 1)], 130)
            .is_err()
    );
    assert_eq!(r.steps(), before);
    assert!(
        r.push(StepAction::KeyDown(MacroKey::LinuxEvdev(30)), 125)
            .is_err()
    );
    r.push_linux_frame(&[rel(121, Axis::X, 2)], 122).unwrap();
    assert!(r.finish(121).is_err());
    assert!(r.finish(110 + MAX_DURATION_US + 1).is_err());
    assert_eq!(r.finish(123).unwrap().len(), 2);
    let mut edges = Recorder::new(0);
    edges
        .push(StepAction::KeyDown(MacroKey::LinuxEvdev(30)), 0)
        .unwrap();
    assert!(edges.push_linux_frame(&[rel(1, Axis::X, 1)], 1).is_err());
}

#[test]
fn recorder_reserves_all_held_releases_in_the_sample_budget() {
    let mut r = Recorder::new(0);
    r.push_linux_frame(&[key(0, 30, true)], 0).unwrap();
    for _ in 0..15 {
        r.push_linux_frame(&vec![rel(0, Axis::X, 1); 4096], 0)
            .unwrap();
    }
    r.push_linux_frame(&vec![rel(0, Axis::X, 1); 4094], 0)
        .unwrap();
    let before = r.steps().to_vec();
    assert!(r.push_linux_frame(&[rel(0, Axis::Y, 1)], 0).is_err());
    assert_eq!(r.steps(), before);
    let result = r.finish(1).unwrap();
    assert_eq!(result.last(), Some(&step(1, vec![key(1, 30, false)])));
    program(result).validate().unwrap();
}
#[test]
fn native_event_requires_named_object_shape() {
    let bad = r#"{"samples":[{"at_us":0,"event":["key",30,true]}]}"#;
    assert!(serde_json::from_str::<Frame>(bad).is_err());
}
#[test]
fn native_axis_requires_a_string_shape() {
    let bad =
        r#"{"samples":[{"at_us":0,"event":{"kind":"relative","axis":{"x":null},"value":1}}]}"#;
    assert!(serde_json::from_str::<Frame>(bad).is_err());
}
