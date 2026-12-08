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
        let reply = decode_reply(&response, request).map_err(ExchangeError::Frame)?;
        match reply.status {
            CommandStatus::Success => return Ok(response),
            CommandStatus::Busy => continue,
            status => return Err(ExchangeError::Status(status)),
        }
    }
    Err(ExchangeError::Busy)
}
