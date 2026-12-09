use super::*;
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
struct Trace {
    frames: Vec<Vec<OutputEvent>>,
    accepted_prefix: Vec<OutputEvent>,
    fail_at: Option<usize>,
    retired: usize,
}
struct Fake(Rc<RefCell<Trace>>);
impl FrameSink for Fake {
    fn write_frame(&mut self, events: &[OutputEvent]) -> io::Result<()> {
        let mut trace = self.0.borrow_mut();
        assert_eq!(trace.retired, 0, "retired device was reused");
        trace.frames.push(events.to_vec());
        if trace.fail_at == Some(trace.frames.len()) {
            trace.accepted_prefix.extend(events.iter().take(1));
            Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "partial fixture write",
            ))
        } else {
            trace.accepted_prefix.extend(events);
            Ok(())
        }
    }
    fn retire(&mut self) {
        self.0.borrow_mut().retired += 1;
    }
}
fn key(code: u16) -> LinuxKeyCode {
    LinuxKeyCode::new(code).unwrap()
}
fn session(keys: &[LinuxKeyCode], axes: &[RelativeAxis]) -> (Session<Fake>, Rc<RefCell<Trace>>) {
    let trace = Rc::new(RefCell::new(Trace::default()));
    let output = Session::new(
        Fake(trace.clone()),
        OutputCapabilities::new(keys, axes).unwrap(),
    );
    (output, trace)
}

#[test]
fn inspected_linux_key_namespace_and_capabilities_are_validated_without_os_access() {
    for code in [0, 0x300, u16::MAX] {
        assert!(LinuxKeyCode::new(code).is_err());
    }
    assert_eq!(key(0x2ff).code(), 0x2ff);
    assert!(OutputCapabilities::new(&[], &[]).is_err());
    assert!(OutputCapabilities::new(&vec![key(30); 768], &[]).is_err());
    assert!(OutputCapabilities::new(&[], &[RelativeAxis::X; 5]).is_err());
    let caps =
        OutputCapabilities::new(&[key(30), key(30)], &[RelativeAxis::X, RelativeAxis::X]).unwrap();
    assert_eq!(caps.keys.len(), 1);
    assert_eq!(caps.axes.len(), 1);
}

#[test]
fn entire_batch_is_checked_before_any_write_or_owned_state_change() {
    let (mut output, trace) = session(&[key(30), key(28)], &[]);
    output.emit(&[OutputEvent::KeyDown(key(30))]).unwrap();
    let before = trace.borrow().frames.clone();
    for bad in [
        vec![OutputEvent::KeyDown(key(28)), OutputEvent::KeyUp(key(96))],
        vec![OutputEvent::KeyDown(key(28)), OutputEvent::KeyDown(key(28))],
        vec![OutputEvent::Relative(RelativeAxis::X, 1)],
        vec![OutputEvent::KeyDown(key(30))],
        vec![OutputEvent::KeyUp(key(28))],
        vec![],
        vec![OutputEvent::KeyUp(key(30)); MAX_FRAME_EVENTS + 1],
    ] {
        assert_eq!(
            output.emit(&bad).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(trace.borrow().frames, before);
        assert_eq!(trace.borrow().retired, 0);
    }
    output.release_all().unwrap();
    assert_eq!(
        trace.borrow().frames.last().unwrap(),
        &[OutputEvent::KeyUp(key(30))]
    );
}

#[test]
fn main_and_keypad_enter_have_separate_linux_ownership_and_drop_releases_only_held_keys() {
    let (mut output, trace) = session(&[key(28), key(96)], &[]);
    output
        .emit(&[OutputEvent::KeyDown(key(28)), OutputEvent::KeyDown(key(96))])
        .unwrap();
    output.emit(&[OutputEvent::KeyUp(key(28))]).unwrap();
    drop(output);
    assert_eq!(
        trace.borrow().frames.last().unwrap(),
        &[OutputEvent::KeyUp(key(96))]
    );
    assert_eq!(trace.borrow().retired, 1);
}

#[test]
fn relative_frames_preserve_signed_values_and_do_not_create_held_inputs() {
    let (mut output, trace) = session(
        &[],
        &[
            RelativeAxis::X,
            RelativeAxis::Y,
            RelativeAxis::Wheel,
            RelativeAxis::HWheel,
        ],
    );
    let events = [
        OutputEvent::Relative(RelativeAxis::X, 16),
        OutputEvent::Relative(RelativeAxis::Y, -4),
        OutputEvent::Relative(RelativeAxis::Wheel, 1),
        OutputEvent::Relative(RelativeAxis::HWheel, i32::MIN),
    ];
    output.emit(&events).unwrap();
    output.release_all().unwrap();
    drop(output);
    assert_eq!(trace.borrow().frames, [events.to_vec()]);
    assert_eq!(trace.borrow().retired, 1);
}

#[test]
fn partial_failure_retires_once_and_never_replays_even_during_drop() {
    let (mut output, trace) = session(&[key(30), key(28)], &[]);
    output.emit(&[OutputEvent::KeyDown(key(30))]).unwrap();
    trace.borrow_mut().fail_at = Some(2);
    let uncertain = [OutputEvent::KeyDown(key(28)), OutputEvent::KeyUp(key(30))];
    let error = output.emit(&uncertain).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
    assert!(error.to_string().contains("partial fixture write"));
    assert!(error.to_string().contains("uncertain"));
    assert_eq!(
        error.get_ref().unwrap().source().unwrap().to_string(),
        "partial fixture write"
    );
    assert_eq!(trace.borrow().retired, 1);
    assert_eq!(
        output.emit(&uncertain).unwrap_err().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(
        output.release_all().unwrap_err().kind(),
        io::ErrorKind::BrokenPipe
    );
    drop(output);
    assert_eq!(trace.borrow().frames.len(), 2);
    assert_eq!(trace.borrow().retired, 1);
    assert_eq!(
        trace.borrow().accepted_prefix,
        [OutputEvent::KeyDown(key(30)), OutputEvent::KeyDown(key(28))]
    );
}

#[test]
fn explicit_release_is_bounded_and_empty_after_success_and_closes_on_cleanup_failure() {
    let keys: Vec<_> = (1..=0x2ff).map(key).collect();
    let (mut output, trace) = session(&keys, &[]);
    for group in keys.chunks(MAX_FRAME_EVENTS) {
        output
            .emit(
                &group
                    .iter()
                    .copied()
                    .map(OutputEvent::KeyDown)
                    .collect::<Vec<_>>(),
            )
            .unwrap();
    }
    let before = trace.borrow().frames.len();
    output.release_all().unwrap();
    let frames = trace.borrow().frames.clone();
    assert!(frames[before..].iter().all(|x| x.len() <= MAX_FRAME_EVENTS));
    let ups: Vec<_> = frames[before..].iter().flatten().copied().collect();
    assert_eq!(
        ups,
        keys.iter()
            .copied()
            .map(OutputEvent::KeyUp)
            .collect::<Vec<_>>()
    );
    output.release_all().unwrap();
    drop(output);
    assert_eq!(trace.borrow().frames, frames);
    assert_eq!(trace.borrow().retired, 1);

    let (mut output, trace) = session(&[key(30), key(28)], &[]);
    output
        .emit(&[OutputEvent::KeyDown(key(30)), OutputEvent::KeyDown(key(28))])
        .unwrap();
    trace.borrow_mut().fail_at = Some(2);
    drop(output);
    assert_eq!(trace.borrow().frames.len(), 2);
    assert_eq!(trace.borrow().retired, 1);
}

#[test]
fn native_admission_and_frame_encoding_use_inspected_linux_abi_without_opening_devices() {
    assert_eq!(
        native::admit(0, 1000).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    assert_eq!(
        native::admit(1, 0).unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
    let name = native::admit(u64::MAX, 1000).unwrap();
    assert_eq!(name, "Razinux macro output ffffffffffffffff");
    assert!(name.len() < 79 && !name.contains('\0'));
    let events = native::encode_frame(&[
        OutputEvent::KeyDown(key(30)),
        OutputEvent::KeyUp(key(96)),
        OutputEvent::KeyDown(key(0x110)),
        OutputEvent::Relative(RelativeAxis::X, 16),
        OutputEvent::Relative(RelativeAxis::Y, -4),
        OutputEvent::Relative(RelativeAxis::Wheel, 1),
        OutputEvent::Relative(RelativeAxis::HWheel, -1),
    ]);
    let values: Vec<_> = events
        .iter()
        .map(|e| (e.event_type().0, e.code(), e.value()))
        .collect();
    // Native evdev::emit appends synchronization itself; no duplicate SYN_REPORT here.
    assert_eq!(
        values,
        [
            (1, 30, 1),
            (1, 96, 0),
            (1, 0x110, 1),
            (2, 0, 16),
            (2, 1, -4),
            (2, 8, 1),
            (2, 6, -1)
        ]
    );
}
