//! Shared 64-byte audio report framing independently measured in the BillieT2
//! and Valkyrie reference implementations. Device-specific value scaling is
//! handled by the model codecs.

pub const REPORT_LENGTH: usize = 64;
const REPORT_ID: u8 = 2;
const TRANSACTION_ID: u8 = 96;
const HEADER_OFFSET: usize = 10;
const DATA_OFFSET: usize = HEADER_OFFSET + 3;
const CHECKSUM_OFFSET: usize = REPORT_LENGTH - 2;
const SUCCESS: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Direct,
    ReceiverHeadset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportError {
    ReportLength(usize),
    ReportId(u8),
    TransactionId(u8),
    Header([u8; 2]),
    DeviceStatus { status: u8, retry: bool },
}

pub(crate) fn empty(route: Route) -> [u8; REPORT_LENGTH] {
    let mut report = [0; REPORT_LENGTH];
    report[0] = REPORT_ID;
    report[2] = TRANSACTION_ID;
    report[9] = match route {
        Route::Direct => 0,
        Route::ReceiverHeadset => 128,
    };
    report
}

pub(crate) fn encode(command: u8, payload: &[u8], route: Route) -> [u8; REPORT_LENGTH] {
    let mut report = empty(route);
    report[6] = 4 + payload.len() as u8;
    report[HEADER_OFFSET..DATA_OFFSET].copy_from_slice(&[command, 0, payload.len() as u8]);
    report[DATA_OFFSET..DATA_OFFSET + payload.len()].copy_from_slice(payload);
    report[CHECKSUM_OFFSET] = report[..CHECKSUM_OFFSET]
        .iter()
        .fold(0, |checksum, &byte| checksum ^ byte);
    report
}

pub(crate) fn reply_payload(command: u8, report: &[u8]) -> Result<&[u8], ReportError> {
    if report.len() != REPORT_LENGTH {
        return Err(ReportError::ReportLength(report.len()));
    }
    if report[0] != REPORT_ID {
        return Err(ReportError::ReportId(report[0]));
    }
    if report[2] != TRANSACTION_ID {
        return Err(ReportError::TransactionId(report[2]));
    }
    let header = [report[HEADER_OFFSET], report[HEADER_OFFSET + 1]];
    if header != [command, 1] {
        return Err(ReportError::Header(header));
    }
    if report[1] != SUCCESS {
        return Err(ReportError::DeviceStatus {
            status: report[1],
            retry: matches!(report[1], 1 | 3),
        });
    }
    Ok(&report[DATA_OFFSET..CHECKSUM_OFFSET])
}
