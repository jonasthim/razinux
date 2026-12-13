//! Serialized feature-report exchange. Retry counts are bounded; ioctl duration
//! remains controlled by the operating system and is not a cancellable deadline.
use razinux_protocol::{
    frame25::{ReplyError, decode_reply},
    protocol25::CommandStatus,
};
use std::{io, time::Duration};

pub trait FeatureReports {
    fn send(&mut self, report: &[u8]) -> io::Result<()>;
    fn receive(&mut self, report: &mut [u8]) -> io::Result<usize>;
}

#[derive(Debug)]
pub enum ExchangeError {
    Io(io::Error),
    Length(usize),
    Frame(ReplyError),
    Status(CommandStatus),
    Busy,
}

pub fn exchange(
    device: &mut impl FeatureReports,
    request: &[u8; 90],
    sleep: &mut impl FnMut(Duration),
) -> Result<[u8; 91], ExchangeError> {
    let (response, status) = exchange_reply(device, request, sleep)?;
    if status != CommandStatus::Success {
        return Err(ExchangeError::Status(status));
    }
    Ok(response)
}

/// Retain the correlated report and its classified terminal status for callers
/// that also need to inspect the raw status byte and echoed command selectors.
pub(crate) fn exchange_reply(
    device: &mut impl FeatureReports,
    request: &[u8; 90],
    sleep: &mut impl FnMut(Duration),
) -> Result<([u8; 91], CommandStatus), ExchangeError> {
    let mut report = [0; 91];
    report[1..].copy_from_slice(request);
    device.send(&report).map_err(ExchangeError::Io)?;
    // The pinned middleware declares 30 ms wireless spacing and ten IN
    // attempts. Diagnostic exchanges never resend an OUT operation blindly.
    for _ in 0..10 {
        sleep(Duration::from_millis(30));
        let mut response = [0; 91];
        let count = device.receive(&mut response).map_err(ExchangeError::Io)?;
        if count != response.len() {
            return Err(ExchangeError::Length(count));
        }
        let status = decode_reply(&response, request)
            .map_err(ExchangeError::Frame)?
            .status;
        if status != CommandStatus::Busy {
            return Ok((response, status));
        }
    }
    Err(ExchangeError::Busy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_protocol::frame25::Protocol25Encoder;

    struct Reports {
        response: [u8; 91],
        writes: usize,
    }

    impl FeatureReports for Reports {
        fn send(&mut self, _: &[u8]) -> io::Result<()> {
            self.writes += 1;
            Ok(())
        }

        fn receive(&mut self, report: &mut [u8]) -> io::Result<usize> {
            report.copy_from_slice(&self.response);
            Ok(self.response.len())
        }
    }

    #[test]
    fn terminal_replies_keep_refusal_bytes_and_echoed_selectors_distinct() {
        let request = Protocol25Encoder::default()
            .encode([10, 2, 13], &[4, 31, 1, 2, 2, 0, 7], None)
            .unwrap();
        for raw_status in [3, 6] {
            let mut response = [0; 91];
            response[1..].copy_from_slice(&request);
            response[1] = raw_status;
            let mut reports = Reports {
                response,
                writes: 0,
            };
            let (observed, status) = exchange_reply(&mut reports, &request, &mut |_| {}).unwrap();
            assert_eq!(status, CommandStatus::Failed);
            assert_eq!(observed, response);
            assert_eq!(reports.writes, 1);
        }
    }
}
