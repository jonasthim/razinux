use super::*;
use razinux_core::workspace::{LinuxInputSample, MacroStep, RunMode};

fn program(steps: Vec<MacroStep>) -> Macro {
    Macro {
        id: "c6d4698a-e178-4d3e-a5b1-d561e4aaeb44".parse().unwrap(),
        name: "Linux keyboard and pointer".to_owned(),
        steps,
        run: RunMode::Once,
        speed_pct: 100,
        keep_delays: true,
    }
}

fn frame(at_us: u64, events: impl IntoIterator<Item = LinuxInputEvent>) -> MacroStep {
    MacroStep {
        at_us,
        action: StepAction::LinuxInputFrame(LinuxInputFrame {
            samples: events
                .into_iter()
                .map(|event| LinuxInputSample {
                    at_us: at_us - 1,
                    event,
                })
                .collect(),
        }),
    }
}

fn key(code: u16, down: bool) -> LinuxInputEvent {
    LinuxInputEvent::Key { code, down }
}

fn rel(axis: LinuxRelativeAxis, value: i32) -> LinuxInputEvent {
    LinuxInputEvent::Relative { axis, value }
}

#[test]
fn emits_one_ordered_batch_at_the_report_time_and_releases_on_cancel() {
    let plan = LinuxMacroPlan::prepare(program(vec![
        frame(
            20_000,
            [
                key(30, true),
                key(272, true),
                rel(LinuxRelativeAxis::X, -16),
                rel(LinuxRelativeAxis::WheelHighResolution, 120),
                rel(LinuxRelativeAxis::HWheelHighResolution, -31),
            ],
        ),
        frame(200_000, [key(30, false), key(272, false)]),
    ]))
    .unwrap();
    let mut player = plan.player;
    let reports = std::cell::RefCell::new(Vec::new());
    let mut output = MacroSink(|events: &[OutputEvent]| {
        reports.borrow_mut().push(events.to_vec());
        Ok(())
    });
    let keyboard = LinuxKeyCode::new(30).unwrap();
    let button = LinuxKeyCode::new(272).unwrap();

    player.trigger(true, 10_000, &mut output).unwrap();
    assert_eq!(
        player.poll(29_999, &mut output).unwrap(),
        PlaybackState::Running
    );
    assert!(reports.borrow().is_empty());

    assert_eq!(
        player.poll(30_000, &mut output).unwrap(),
        PlaybackState::Running
    );
    assert_eq!(
        reports.borrow().as_slice(),
        &[vec![
            OutputEvent::KeyDown(keyboard),
            OutputEvent::KeyDown(button),
            OutputEvent::Relative(RelativeAxis::X, -16),
            OutputEvent::Relative(RelativeAxis::WheelHighResolution, 120),
            OutputEvent::Relative(RelativeAxis::HWheelHighResolution, -31),
        ]]
    );

    player.cancel(&mut output).unwrap();
    assert_eq!(
        player.poll(300_000, &mut output).unwrap(),
        PlaybackState::Finished
    );
    assert_eq!(
        &reports.borrow()[1..],
        &[
            vec![OutputEvent::KeyUp(keyboard)],
            vec![OutputEvent::KeyUp(button)]
        ]
    );
}

#[test]
fn rejects_an_entire_program_with_unsupported_late_input() {
    let cases = [
        (
            StepAction::KeyDown(MacroKey::DesktopPhysical("KeyA".to_owned())),
            "Linux EV_KEY",
        ),
        (frame(2, [rel(LinuxRelativeAxis::X, 0)]).action, "zero"),
        (
            frame(2, (0..8).map(|_| rel(LinuxRelativeAxis::X, 1))).action,
            "at most 7",
        ),
        (
            StepAction::KeyDown(MacroKey::LinuxEvdev(30)),
            "already held",
        ),
    ];
    for (action, expected) in cases {
        let Err(error) = LinuxMacroPlan::prepare(program(vec![
            frame(1, [key(30, true)]),
            MacroStep { at_us: 2, action },
        ])) else {
            panic!("accepted a program with {expected}");
        };
        assert!(error.to_string().contains(expected), "{error}");
    }
}

#[test]
fn accepts_single_edges_and_reports_at_the_exact_conservative_bound() {
    let keys = [30, 48, 46, 32, 18, 33, 34];
    let mut steps = vec![frame(1, keys.map(|code| key(code, true)))];
    steps.extend(keys.map(|code| MacroStep {
        at_us: 2,
        action: StepAction::KeyUp(MacroKey::LinuxEvdev(code)),
    }));
    assert!(LinuxMacroPlan::prepare(program(steps)).is_ok());
}

#[test]
fn passes_writer_failure_to_the_scheduler_without_claiming_no_delivery() {
    let mut output = MacroSink(|_: &[OutputEvent]| Err(io::Error::other("capture lost")));
    let StepAction::LinuxInputFrame(frame) = frame(1, [key(30, true)]).action else {
        unreachable!();
    };

    assert_eq!(
        output.emit_linux_frame(&frame),
        Err(FrameOutputError::Uncertain("capture lost".to_owned()))
    );
}
