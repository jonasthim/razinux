use razinux_core::{
    macro_runtime::{FrameOutputError, MacroOutput, PlaybackState, Player},
    workspace::{
        LinuxInputEvent as Event, LinuxInputFrame as Frame, LinuxInputSample as Sample,
        LinuxRelativeAxis as Axis, Macro, MacroKey, MacroStep, RunMode, StepAction,
    },
};
#[derive(Default)]
struct Output {
    frames: Vec<Frame>,
    edges: Vec<StepAction>,
    fail_frame: bool,
    fail_release: bool,
}
impl MacroOutput for Output {
    fn emit(&mut self, action: &StepAction) -> Result<(), String> {
        self.edges.push(action.clone());
        if self.fail_release {
            self.fail_release = false;
            Err("release uncertain".into())
        } else {
            Ok(())
        }
    }
    fn emit_linux_frame(&mut self, frame: &Frame) -> Result<(), FrameOutputError> {
        self.frames.push(frame.clone());
        if self.fail_frame {
            Err(FrameOutputError::Uncertain("partial frame".into()))
        } else {
            Ok(())
        }
    }
}
fn key(at_us: u64, code: u16, down: bool) -> Sample {
    Sample {
        at_us,
        event: Event::Key { code, down },
    }
}
fn rel(at_us: u64, value: i32) -> Sample {
    Sample {
        at_us,
        event: Event::Relative {
            axis: Axis::X,
            value,
        },
    }
}
fn program(frames: Vec<(u64, Vec<Sample>)>) -> Macro {
    Macro {
        id: uuid::Uuid::new_v4(),
        name: "Frames".into(),
        steps: frames
            .into_iter()
            .map(|(at_us, samples)| MacroStep {
                at_us,
                action: StepAction::LinuxInputFrame(Frame { samples }),
            })
            .collect(),
        run: RunMode::Once,
        speed_pct: 100,
        keep_delays: true,
    }
}
#[test]
fn one_atomic_callback_at_report_time_keeps_order_and_sample_times() {
    let rows = vec![
        key(0, 272, true),
        rel(5, 9),
        rel(6, -9),
        key(10, 272, false),
    ];
    let mut p = Player::new(program(vec![(25, rows.clone())])).unwrap();
    let mut o = Output::default();
    p.trigger(true, 1000, &mut o).unwrap();
    p.poll(1024, &mut o).unwrap();
    assert!(o.frames.is_empty());
    assert_eq!(p.poll(1025, &mut o).unwrap(), PlaybackState::Finished);
    assert_eq!(o.frames, vec![Frame { samples: rows }]);
    assert!(o.edges.is_empty());
}
#[test]
fn failed_partial_frame_owns_every_possible_down_even_if_later_up_was_planned() {
    let mut p = Player::new(program(vec![(
        10,
        vec![key(0, 30, true), rel(5, 2), key(10, 30, false)],
    )]))
    .unwrap();
    let mut o = Output {
        fail_frame: true,
        fail_release: true,
        ..Default::default()
    };
    p.trigger(true, 0, &mut o).unwrap();
    assert!(p.poll(10, &mut o).is_err());
    assert_eq!(p.state(), PlaybackState::Stopping);
    assert_eq!(o.frames.len(), 1);
    assert!(p.poll(11, &mut o).is_err());
    assert_eq!(p.state(), PlaybackState::Stopping);
    assert_eq!(p.poll(12, &mut o).unwrap(), PlaybackState::Finished);
    assert_eq!(o.frames.len(), 1);
    assert_eq!(
        o.edges,
        vec![StepAction::KeyUp(MacroKey::LinuxEvdev(30)); 2]
    );
}
#[test]
fn oversized_atomic_frames_yield_between_reports_without_splitting_callbacks() {
    let mut p = Player::new(program(vec![
        (0, vec![rel(0, 1); 300]),
        (0, vec![rel(0, -1); 300]),
    ]))
    .unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    assert_eq!(p.poll(0, &mut o).unwrap(), PlaybackState::Running);
    assert_eq!(o.frames.len(), 1);
    assert_eq!(p.poll(0, &mut o).unwrap(), PlaybackState::Finished);
    assert_eq!(o.frames.len(), 2);
    assert!(o.edges.is_empty());
}
#[test]
fn speed_changes_report_schedule_but_never_rewrites_frame_payload() {
    let rows = vec![rel(0, 15), rel(20, -15)];
    let mut m = program(vec![(25, rows.clone())]);
    m.speed_pct = 200;
    let mut p = Player::new(m).unwrap();
    let mut o = Output::default();
    p.trigger(true, 100, &mut o).unwrap();
    p.poll(111, &mut o).unwrap();
    assert!(o.frames.is_empty());
    p.poll(112, &mut o).unwrap();
    assert_eq!(o.frames, vec![Frame { samples: rows }]);
}
#[test]
fn unsupported_group_output_is_explicit_and_never_flattens_motion() {
    struct EdgesOnly(usize);
    impl MacroOutput for EdgesOnly {
        fn emit(&mut self, _: &StepAction) -> Result<(), String> {
            self.0 += 1;
            Ok(())
        }
    }
    let mut p = Player::new(program(vec![(0, vec![rel(0, 3)])])).unwrap();
    let mut o = EdgesOnly(0);
    p.trigger(true, 0, &mut o).unwrap();
    assert!(p.poll(0, &mut o).is_err());
    assert_eq!(o.0, 0);
    assert_eq!(p.poll(1, &mut o).unwrap(), PlaybackState::Finished);
}
fn assert_unsupported_keyed_frame_cleanup(paired: bool, previously_held: bool) {
    #[derive(Default)]
    struct EdgesOnly(Vec<StepAction>);
    impl MacroOutput for EdgesOnly {
        fn emit(&mut self, action: &StepAction) -> Result<(), String> {
            self.0.push(action.clone());
            Ok(())
        }
    }
    let mut samples = vec![];
    if previously_held {
        // Even a planned Up cannot retire an existing lease when no write ran.
        samples.push(key(10, 31, false));
    }
    samples.push(key(10, 30, true));
    if paired {
        samples.push(key(10, 30, false));
    }
    let mut m = program(vec![(10, samples)]);
    if previously_held {
        m.steps.insert(
            0,
            MacroStep {
                at_us: 0,
                action: StepAction::KeyDown(MacroKey::LinuxEvdev(31)),
            },
        );
    }
    let mut p = Player::new(m).unwrap();
    let mut o = EdgesOnly::default();
    p.trigger(true, 0, &mut o).unwrap();
    assert_eq!(p.poll(0, &mut o).unwrap(), PlaybackState::Running);
    assert!(p.poll(10, &mut o).is_err());
    assert_eq!(p.state(), PlaybackState::Stopping);
    assert_eq!(p.poll(11, &mut o).unwrap(), PlaybackState::Finished);
    let expected = if previously_held {
        vec![
            StepAction::KeyDown(MacroKey::LinuxEvdev(31)),
            StepAction::KeyUp(MacroKey::LinuxEvdev(31)),
        ]
    } else {
        vec![]
    };
    assert_eq!(o.0, expected);
}
#[test]
fn unsupported_paired_frame_never_releases_an_unowned_key() {
    assert_unsupported_keyed_frame_cleanup(true, false);
}
#[test]
fn unsupported_unpaired_frame_never_releases_an_unowned_key() {
    assert_unsupported_keyed_frame_cleanup(false, false);
}
#[test]
fn unsupported_paired_frame_retains_previous_release_duties() {
    assert_unsupported_keyed_frame_cleanup(true, true);
}
#[test]
fn unsupported_unpaired_frame_retains_previous_release_duties() {
    assert_unsupported_keyed_frame_cleanup(false, true);
}
#[test]
fn uncertain_frame_cleanup_yields_with_all_potential_keys_retained() {
    let rows = (1..=300)
        .flat_map(|code| [key(0, code, true), key(0, code, false)])
        .collect();
    let mut p = Player::new(program(vec![(0, rows)])).unwrap();
    let mut o = Output {
        fail_frame: true,
        ..Default::default()
    };
    p.trigger(true, 0, &mut o).unwrap();
    assert!(p.poll(0, &mut o).is_err());
    assert!(p.poll(1, &mut o).is_err());
    assert_eq!(p.state(), PlaybackState::Stopping);
    assert_eq!(o.edges.len(), 256);
    assert_eq!(p.poll(2, &mut o).unwrap(), PlaybackState::Finished);
    assert_eq!(o.edges.len(), 300);
    assert_eq!(o.frames.len(), 1);
}
#[test]
fn failed_release_batch_cannot_starve_other_potential_keys() {
    #[derive(Default)]
    struct Sticky {
        fail: bool,
        released: Vec<u16>,
    }
    impl MacroOutput for Sticky {
        fn emit(&mut self, action: &StepAction) -> Result<(), String> {
            let StepAction::KeyUp(MacroKey::LinuxEvdev(code)) = action else {
                panic!("unexpected action")
            };
            if self.fail && *code <= 256 {
                return Err("temporarily failed".into());
            }
            self.released.push(*code);
            Ok(())
        }
        fn emit_linux_frame(&mut self, _: &Frame) -> Result<(), FrameOutputError> {
            Err(FrameOutputError::Uncertain("partial".into()))
        }
    }
    let rows = (1..=300)
        .flat_map(|code| [key(0, code, true), key(0, code, false)])
        .collect();
    let mut p = Player::new(program(vec![(0, rows)])).unwrap();
    let mut o = Sticky {
        fail: true,
        ..Default::default()
    };
    p.trigger(true, 0, &mut o).unwrap();
    assert!(p.poll(0, &mut o).is_err());
    assert!(p.poll(1, &mut o).is_err());
    assert!(p.poll(2, &mut o).is_err());
    assert_eq!(o.released, (257..=300).collect::<Vec<_>>());
    o.fail = false;
    assert_eq!(p.poll(3, &mut o).unwrap(), PlaybackState::Finished);
    assert_eq!(o.released.len(), 300);
}
