use razinux_platform::transport25::{ExchangeError, FeatureReports, exchange};
use razinux_protocol::{frame25::ReplyError, protocol25::CommandStatus};
use std::{collections::VecDeque, io, time::Duration};

struct Reports {
    sent: Vec<Vec<u8>>,
    replies: VecDeque<Vec<u8>>,
    fail_send: bool,
}
impl FeatureReports for Reports {
    fn send(&mut self, report: &[u8]) -> io::Result<()> {
        self.sent.push(report.to_vec());
        if self.fail_send {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "fixture permission denied",
            ))
        } else {
            Ok(())
        }
    }
    fn receive(&mut self, report: &mut [u8]) -> io::Result<usize> {
        let next = self
            .replies
            .pop_front()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "fixture disconnected"))?;
        report[..next.len()].copy_from_slice(&next);
        Ok(next.len())
    }
}
fn reports(replies: Vec<Vec<u8>>) -> Reports {
    Reports {
        sent: vec![],
        replies: replies.into(),
        fail_send: false,
    }
}
fn response(status: u8) -> Vec<u8> {
    let mut r = vec![0; 91];
    r[1..11].copy_from_slice(&[status, 0, 0, 0, 0, 2, 0, 0x81, 1, 2]);
    r[89] = 0x80;
    r
}
const REQUEST: [u8; 90] = {
    let mut r = [0; 90];
    r[5] = 2;
    r[7] = 0x81;
    r[88] = 0x83;
    r
};

#[test]
fn sends_one_report_id_prefixed_request_and_returns_the_correlated_reply() {
    let mut device = reports(vec![response(2)]);
    let mut sleeps = vec![];
    assert_eq!(
        exchange(&mut device, &REQUEST, &mut |t| sleeps.push(t))
            .unwrap()
            .as_slice(),
        response(2)
    );
    assert_eq!(device.sent.len(), 1);
    assert_eq!(device.sent[0][0], 0);
    assert_eq!(&device.sent[0][1..], REQUEST);
    assert_eq!(sleeps, vec![Duration::from_millis(30)]);
}

#[test]
fn polls_busy_without_resending_and_stops_after_ten_reads() {
    let mut device = reports(vec![response(1), response(1), response(2)]);
    let mut sleeps = vec![];
    assert!(exchange(&mut device, &REQUEST, &mut |t| sleeps.push(t)).is_ok());
    assert_eq!(sleeps.len(), 3);
    assert_eq!(device.sent.len(), 1);
    let mut device = reports(vec![response(1); 11]);
    let mut sleeps = vec![];
    assert!(matches!(
        exchange(&mut device, &REQUEST, &mut |t| sleeps.push(t)),
        Err(ExchangeError::Busy)
    ));
    assert_eq!(sleeps.len(), 10);
    assert_eq!(device.replies.len(), 1);
    assert_eq!(device.sent.len(), 1);
}

#[test]
fn stale_transaction_corrupt_checksum_and_short_reply_abort_without_resending() {
    let mut stale = response(2);
    stale[2] = 1;
    let mut corrupt = response(2);
    corrupt[9] ^= 1;
    for (bytes, expected) in [
        (stale, ReplyError::Correlation),
        (corrupt, ReplyError::Checksum),
    ] {
        let mut device = reports(vec![bytes, response(2)]);
        assert!(
            matches!(exchange(&mut device,&REQUEST,&mut |_|{}),Err(ExchangeError::Frame(e)) if e==expected)
        );
        assert_eq!(device.sent.len(), 1);
        assert_eq!(device.replies.len(), 1);
    }
    let mut device = reports(vec![vec![0; 90], response(2)]);
    assert!(matches!(
        exchange(&mut device, &REQUEST, &mut |_| {}),
        Err(ExchangeError::Length(90))
    ));
    assert_eq!(device.replies.len(), 1);
}

#[test]
fn failed_or_unsupported_commands_are_not_retried_or_promoted_to_success() {
    for (byte, status) in [
        (0, CommandStatus::NewCommand),
        (3, CommandStatus::Failed),
        (4, CommandStatus::Timeout),
        (5, CommandStatus::NotSupported),
    ] {
        let mut device = reports(vec![response(byte), response(2)]);
        assert!(
            matches!(exchange(&mut device,&REQUEST,&mut |_|{}),Err(ExchangeError::Status(s)) if s==status)
        );
        assert_eq!(device.sent.len(), 1);
        assert_eq!(device.replies.len(), 1);
    }
}

#[test]
fn send_permission_and_receive_disconnect_errors_stop_immediately() {
    let mut device = reports(vec![response(2)]);
    device.fail_send = true;
    let mut sleeps = 0;
    assert!(
        matches!(exchange(&mut device,&REQUEST,&mut |_|sleeps+=1),Err(ExchangeError::Io(e)) if e.kind()==io::ErrorKind::PermissionDenied)
    );
    assert_eq!(sleeps, 0);
    assert_eq!(device.replies.len(), 1);
    let mut device = reports(vec![]);
    assert!(
        matches!(exchange(&mut device,&REQUEST,&mut |_|{}),Err(ExchangeError::Io(e)) if e.kind()==io::ErrorKind::NotConnected)
    );
    assert_eq!(device.sent.len(), 1);
}
