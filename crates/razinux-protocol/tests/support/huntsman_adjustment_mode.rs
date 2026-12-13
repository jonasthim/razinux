use super::{WirePair, analog_frames, exchange, patch_reply};
use razinux_protocol::{
    frame25::Protocol25Encoder,
    keyboard25::huntsman_actuation::adjustment::{
        ApplyError, Mode, ReportError, apply_with_transport, read_with_transport,
    },
};

#[path = "huntsman_adjustment_notifications.rs"]
mod notifications;

fn capture() -> [WirePair; 6] {
    analog_frames(include_str!(
        "../fixtures/huntsman-adjustment-mode-replay.hex"
    ))
    .try_into()
    .unwrap()
}

fn apply<const N: usize>(
    expected: Mode,
    target: Mode,
    trace: [WirePair; N],
) -> Result<Mode, ApplyError<()>> {
    let mut trace = trace.into_iter();
    let result = apply_with_transport(
        expected,
        target,
        &mut Protocol25Encoder::default(),
        |request| Ok::<_, ()>(exchange(&trace.next().unwrap(), request)),
    );
    assert!(trace.next().is_none());
    result
}

#[test]
fn enters_and_exits_adjustment_mode_with_independent_reads() {
    let [normal, enable, adjusted, disable, restored, _] = capture();
    let observed = read_with_transport(&mut Protocol25Encoder::default(), |request| {
        Ok::<_, ()>(exchange(&normal, request))
    })
    .unwrap();
    assert_eq!(observed, Mode::Disabled);
    let enabled = apply(observed, Mode::Enabled, [normal, enable, adjusted]).unwrap();
    assert_eq!(enabled, Mode::Enabled);
    assert_eq!(
        apply(enabled, observed, [adjusted, disable, restored]),
        Ok(observed)
    );
}

#[test]
fn stale_baseline_and_no_op_never_set_the_mode() {
    let [_, _, adjusted, ..] = capture();
    assert_eq!(
        apply(Mode::Disabled, Mode::Enabled, [adjusted]),
        Err(ApplyError::BaselineChanged(Mode::Enabled))
    );
    assert_eq!(
        apply(Mode::Enabled, Mode::Enabled, []),
        Err(ApplyError::Unchanged)
    );
}

#[test]
fn acknowledgement_alone_cannot_verify_adjustment_mode() {
    let [normal, mut enable, _, _, _, stale] = capture();
    assert_eq!(
        apply(Mode::Disabled, Mode::Enabled, [normal, enable, stale]),
        Err(ApplyError::ReadbackMismatch(Mode::Disabled))
    );
    patch_reply(&mut enable.1, 9, 0);
    assert_eq!(
        apply(Mode::Disabled, Mode::Enabled, [normal, enable]),
        Err(ApplyError::UnexpectedAcknowledgement(Mode::Disabled))
    );
}

#[test]
fn read_refuses_another_selector_and_unrecognised_mode() {
    let [mut other_selector, _, mut invalid_mode, ..] = capture();
    patch_reply(&mut other_selector.1, 8, 2);
    patch_reply(&mut invalid_mode.1, 9, 3);
    for (pair, error) in [
        (other_selector, ReportError::UnexpectedSelector(2)),
        (invalid_mode, ReportError::UnknownMode(3)),
    ] {
        assert_eq!(
            read_with_transport(&mut Protocol25Encoder::default(), |request| {
                Ok::<_, ()>(exchange(&pair, request))
            }),
            Err(error)
        );
    }
}
