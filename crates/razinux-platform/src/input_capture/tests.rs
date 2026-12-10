use super::*;

#[test]
fn an_interrupted_read_is_not_an_empty_queue_and_retires_even_with_a_partial() {
    for partial in [false, true] {
        let mut reads = vec![];
        if partial {
            reads.push(Ok(vec![raw(100, 1, 30, 1)]));
        }
        reads.extend([
            Err(io::ErrorKind::Interrupted.into()),
            Ok(vec![raw(110, 1, 30, 1), raw(110, 0, 0, 0)]),
        ]);
        let (mut c, dropped) = make(reads);
        if partial {
            assert_eq!(
                c.next().unwrap(),
                CaptureRead::Pending {
                    partial_frame: true
                }
            );
        }
        assert_eq!(c.next().unwrap_err().kind(), io::ErrorKind::Interrupted);
        assert!(dropped.get());
        assert_eq!(c.next().unwrap(), CaptureRead::Closed);
    }
}

#[test]
fn native_sized_read_batches_expose_only_rust_buffered_partial_state_until_report() {
    let (mut capture, _) = make(vec![
        Err(io::ErrorKind::WouldBlock.into()),
        Ok(vec![raw(1, 4, 4, 0); 128]),
        Ok([vec![raw(1, 4, 4, 0); 72], vec![raw(2, 0, 0, 0)]].concat()),
        Err(io::ErrorKind::WouldBlock.into()),
    ]);
    assert_eq!(
        capture.next().unwrap(),
        CaptureRead::Pending {
            partial_frame: false
        }
    );
    assert_eq!(
        capture.next().unwrap(),
        CaptureRead::Pending {
            partial_frame: true
        }
    );
    let CaptureRead::Frame(frame) = capture.next().unwrap() else {
        panic!("Complete frame required")
    };
    assert_eq!((frame.events.len(), frame.report_at_us), (200, 2));
    assert_eq!(
        capture.next().unwrap(),
        CaptureRead::Pending {
            partial_frame: false
        }
    );
}

#[test]
fn observed_clock_conversion_is_checked_and_truncates_only_submicrosecond_fraction() {
    use super::observation::clock_micros;
    assert_eq!(clock_micros(1, 123_456_789).unwrap(), 1_123_456);
    assert_eq!(clock_micros(0, 999).unwrap(), 0);
    assert_eq!(
        clock_micros(18_446_744_073_709, 551_615_000).unwrap(),
        u64::MAX
    );
    for (seconds, nanos) in [
        (-1, 0),
        (0, -1),
        (0, 1_000_000_000),
        (18_446_744_073_709, 551_616_000),
        (i64::MAX, 0),
    ] {
        assert!(clock_micros(seconds, nanos).is_err());
    }
}
use std::collections::VecDeque;

struct Inert {
    reads: VecDeque<io::Result<Vec<RawSample>>>,
    dropped: std::rc::Rc<std::cell::Cell<bool>>,
}
impl Drop for Inert {
    fn drop(&mut self) {
        self.dropped.set(true);
    }
}
impl Source for Inert {
    fn read(&mut self, out: &mut [RawSample]) -> io::Result<usize> {
        let rows = self
            .reads
            .pop_front()
            .unwrap_or_else(|| Err(io::ErrorKind::WouldBlock.into()))?;
        out[..rows.len()].copy_from_slice(&rows);
        Ok(rows.len())
    }
}
fn raw(us: i64, kind: u16, code: u16, value: i32) -> RawSample {
    RawSample {
        seconds: us / 1_000_000,
        microseconds: us % 1_000_000,
        event_type: kind,
        code,
        value,
    }
}
fn make(
    reads: Vec<io::Result<Vec<RawSample>>>,
) -> (Capture<Inert>, std::rc::Rc<std::cell::Cell<bool>>) {
    let dropped = std::rc::Rc::new(std::cell::Cell::new(false));
    (
        Capture::new(Inert {
            reads: reads.into(),
            dropped: dropped.clone(),
        }),
        dropped,
    )
}
#[test]
fn complete_frames_keep_kernel_time_linux_identity_and_signed_values() {
    let (mut c, _) = make(vec![Ok(vec![
        raw(7, 1, 28, 1),
        raw(7, 1, 96, 2),
        raw(7, 2, 11, -120),
        raw(7, 4, 4, 0xdead),
        raw(7, 0, 0, 0),
        raw(8, 1, 28, 0),
        raw(8, 0, 0, 1),
    ])]);
    let CaptureRead::Frame(f) = c.next().unwrap() else {
        panic!("expected frame")
    };
    assert_eq!(f.report_at_us, 7);
    assert_eq!(f.events.len(), 4);
    assert_eq!(
        f.events[0].kind(),
        SampleKind::Key(LinuxKeyCode::new(28).unwrap(), KeyValue::Down)
    );
    assert_eq!(
        f.events[1].kind(),
        SampleKind::Key(LinuxKeyCode::new(96).unwrap(), KeyValue::Repeat)
    );
    assert_eq!(
        f.events[2].kind(),
        SampleKind::Relative {
            code: 11,
            value: -120
        }
    );
    assert_eq!(
        f.events[3].kind(),
        SampleKind::Other {
            event_type: 4,
            code: 4,
            value: 0xdead
        }
    );
    assert!(matches!(
        c.next().unwrap(),
        CaptureRead::Frame(InputFrame {
            report_at_us: 8,
            ..
        })
    ));
}
#[test]
fn partial_frame_survives_pending_but_is_never_delivered_early() {
    let (mut c, _) = make(vec![
        Ok(vec![raw(1, 1, 30, 1)]),
        Err(io::ErrorKind::WouldBlock.into()),
        Ok(vec![raw(2, 0, 0, 0)]),
    ]);
    for _ in 0..2 {
        assert_eq!(
            c.next().unwrap(),
            CaptureRead::Pending {
                partial_frame: true
            }
        );
    }
    let CaptureRead::Frame(f) = c.next().unwrap() else {
        panic!()
    };
    assert_eq!(f.events.len(), 1);
    assert_eq!(f.events[0].at_us, 1);
    assert_eq!(f.report_at_us, 2);
}
#[test]
fn queue_loss_closes_immediately_and_never_splices_later_events() {
    let (mut c, dropped) = make(vec![Ok(vec![
        raw(1, 1, 30, 1),
        raw(2, 0, 3, 0),
        raw(3, 1, 30, 0),
        raw(3, 0, 0, 0),
    ])]);
    assert_eq!(c.next().unwrap(), CaptureRead::Lost(InputLoss::SynDropped));
    assert!(dropped.get());
    assert_eq!(c.next().unwrap(), CaptureRead::Closed);
}
#[test]
fn invalid_or_regressing_time_invalidates_capture_without_normalization() {
    for last in [
        RawSample {
            microseconds: 1_000_000,
            ..raw(0, 0, 0, 0)
        },
        RawSample {
            seconds: -1,
            ..raw(0, 0, 0, 0)
        },
        raw(1, 0, 0, 0),
    ] {
        let (mut c, dropped) = make(vec![Ok(vec![raw(2, 1, 30, 1), last])]);
        assert!(matches!(
            c.next().unwrap(),
            CaptureRead::Lost(InputLoss::InvalidTimestamp | InputLoss::TimestampRegression)
        ));
        assert!(dropped.get());
    }
}
#[test]
fn oversized_frame_retires_bounded_capture() {
    let (mut c, dropped) = make(
        (0..=MAX_CAPTURE_FRAME_EVENTS / READ_BATCH)
            .map(|_| Ok(vec![raw(1, 4, 4, 0); READ_BATCH]))
            .collect(),
    );
    for _ in 0..MAX_CAPTURE_FRAME_EVENTS / READ_BATCH {
        assert_eq!(
            c.next().unwrap(),
            CaptureRead::Pending {
                partial_frame: true
            }
        );
    }
    assert_eq!(c.next().unwrap(), CaptureRead::Lost(InputLoss::FrameLimit));
    assert!(dropped.get());
}
#[test]
fn eof_and_disconnect_report_discarded_partial_frame_and_close() {
    for (end, reason) in [
        (Ok(vec![]), InputEnd::Eof),
        (
            Err(io::Error::from_raw_os_error(nix::libc::ENODEV)),
            InputEnd::Unavailable,
        ),
    ] {
        let (mut c, dropped) = make(vec![Ok(vec![raw(1, 1, 30, 1)]), end]);
        assert_eq!(
            c.next().unwrap(),
            CaptureRead::Pending {
                partial_frame: true
            }
        );
        assert_eq!(
            c.next().unwrap(),
            CaptureRead::Ended {
                reason,
                partial_frame_discarded: true,
            }
        );
        assert!(dropped.get());
        assert_eq!(c.next().unwrap(), CaptureRead::Closed);
    }
}
#[test]
fn unavailable_without_a_rust_partial_frame_makes_no_kernel_queue_claim() {
    let (mut c, dropped) = make(vec![
        Err(io::Error::from_raw_os_error(nix::libc::ENODEV)),
        Ok(vec![raw(1, 1, 30, 1)]),
    ]);
    assert_eq!(
        c.next().unwrap(),
        CaptureRead::Ended {
            reason: InputEnd::Unavailable,
            partial_frame_discarded: false
        }
    );
    assert!(dropped.get());
    assert_eq!(c.next().unwrap(), CaptureRead::Closed);
}
#[test]
fn other_io_failure_propagates_original_error_and_retires() {
    let (mut c, dropped) = make(vec![Err(io::Error::from_raw_os_error(nix::libc::EIO))]);
    assert_eq!(c.next().unwrap_err().raw_os_error(), Some(nix::libc::EIO));
    assert!(dropped.get());
    assert_eq!(c.next().unwrap(), CaptureRead::Closed);
}
#[test]
fn root_admission_is_inert_and_denied() {
    assert_eq!(
        native::admit(0).unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
    native::admit(1000).unwrap();
}

#[test]
fn a_closed_capture_cannot_manufacture_a_timed_key_observation() {
    let input = LinuxInput {
        capture: Capture {
            source: None,
            queued: VecDeque::new(),
            frame: Vec::new(),
            last_us: None,
        },
    };
    assert_eq!(
        input.observe().unwrap_err().kind(),
        io::ErrorKind::BrokenPipe
    );
}
