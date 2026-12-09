//! Bounded local capture intent. This module never opens or writes a device.
use crate::{
    device::DeviceId,
    workspace::{Capture, Mark, Report},
};
use serde::Serialize;
pub const MAX_CAPTURE_POLL: usize = 256;
pub const MAX_CAPTURE_REPORTS: usize = 8192;
pub const MAX_CAPTURE_BYTES: usize = 1024 * 1024;
pub const MAX_REPORT_BYTES: usize = 4096;
pub const MAX_CAPTURE_MARKS: usize = 1024;
pub const MAX_MARK_LABEL: usize = 128;
pub const MAX_CAPTURE_MS: u64 = 86_400_000;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CaptureOrigin {
    Demonstration,
    Device,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CaptureDocument {
    pub origin: CaptureOrigin,
    pub capture: Capture,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureError {
    Device,
    Inactive,
    Time,
    Report,
    Capacity,
    Mark,
}
impl std::fmt::Display for CaptureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Device => "Capture device is invalid",
            Self::Inactive => "Capture is no longer active",
            Self::Time => "Capture timestamp is out of order or exceeds 24 hours",
            Self::Report => "Capture report must contain 1 to 4096 bytes",
            Self::Capacity => "Capture reached its report, byte or mark limit",
            Self::Mark => "Capture mark or report reference is invalid",
        })
    }
}
impl std::error::Error for CaptureError {}
fn label_valid(label: &str) -> bool {
    !label.trim().is_empty()
        && label.chars().count() <= MAX_MARK_LABEL
        && !label.chars().any(char::is_control)
}
fn report_valid(report: &Report) -> Result<(), CaptureError> {
    if report.bytes.is_empty() || report.bytes.len() > MAX_REPORT_BYTES {
        return Err(CaptureError::Report);
    }
    if report.at_ms > MAX_CAPTURE_MS {
        return Err(CaptureError::Time);
    }
    Ok(())
}
impl CaptureDocument {
    pub fn validate(&self) -> Result<(), CaptureError> {
        let c = &self.capture;
        if c.device.is_nil() {
            return Err(CaptureError::Device);
        }
        if c.reports.len() > MAX_CAPTURE_REPORTS || c.marks.len() > MAX_CAPTURE_MARKS {
            return Err(CaptureError::Capacity);
        }
        let mut time = 0;
        let mut total = 0;
        for report in &c.reports {
            report_valid(report)?;
            if report.at_ms < time {
                return Err(CaptureError::Time);
            }
            time = report.at_ms;
            total += report.bytes.len();
            if total > MAX_CAPTURE_BYTES {
                return Err(CaptureError::Capacity);
            }
        }
        let mut time = 0;
        let mut previous = None;
        for mark in &c.marks {
            if !label_valid(&mark.label) {
                return Err(CaptureError::Mark);
            }
            if mark.at_ms < time || mark.at_ms > MAX_CAPTURE_MS {
                return Err(CaptureError::Time);
            }
            time = mark.at_ms;
            for &index in &mark.report_indices {
                if previous.is_some_and(|p| index <= p)
                    || c.reports.get(index).is_none_or(|r| r.at_ms > mark.at_ms)
                {
                    return Err(CaptureError::Mark);
                }
                previous = Some(index);
            }
        }
        Ok(())
    }
}
#[derive(Debug)]
pub struct CaptureSession {
    document: CaptureDocument,
    active: bool,
    bytes: usize,
    marked: usize,
}
impl CaptureSession {
    pub fn new(device: DeviceId, origin: CaptureOrigin) -> Result<Self, CaptureError> {
        if device.is_nil() {
            return Err(CaptureError::Device);
        }
        Ok(Self {
            document: CaptureDocument {
                origin,
                capture: Capture {
                    device,
                    reports: vec![],
                    marks: vec![],
                },
            },
            active: true,
            bytes: 0,
            marked: 0,
        })
    }
    pub fn active(&self) -> bool {
        self.active
    }
    pub fn origin(&self) -> CaptureOrigin {
        self.document.origin
    }
    pub fn snapshot(&self) -> &Capture {
        &self.document.capture
    }
    fn check_time(&self, at_ms: u64) -> Result<(), CaptureError> {
        if !self.active {
            return Err(CaptureError::Inactive);
        }
        let last_report = self.snapshot().reports.last().map_or(0, |r| r.at_ms);
        let last_mark = self.snapshot().marks.last().map_or(0, |m| m.at_ms);
        if at_ms > MAX_CAPTURE_MS || at_ms < last_report.max(last_mark) {
            return Err(CaptureError::Time);
        }
        Ok(())
    }
    pub fn append(&mut self, report: Report) -> Result<(), CaptureError> {
        self.check_time(report.at_ms)?;
        report_valid(&report)?;
        if self.snapshot().reports.len() >= MAX_CAPTURE_REPORTS
            || self.bytes + report.bytes.len() > MAX_CAPTURE_BYTES
        {
            return Err(CaptureError::Capacity);
        }
        self.bytes += report.bytes.len();
        self.document.capture.reports.push(report);
        Ok(())
    }
    pub fn mark(&mut self, at_ms: u64, label: &str) -> Result<(), CaptureError> {
        self.check_time(at_ms)?;
        if !label_valid(label) {
            return Err(CaptureError::Mark);
        }
        if self.snapshot().marks.len() >= MAX_CAPTURE_MARKS {
            return Err(CaptureError::Capacity);
        }
        let end = self.snapshot().reports.len();
        self.document.capture.marks.push(Mark {
            at_ms,
            label: label.trim().into(),
            report_indices: (self.marked..end).collect(),
        });
        self.marked = end;
        Ok(())
    }
    pub fn stop(&mut self) -> Result<CaptureDocument, CaptureError> {
        if !self.active {
            return Err(CaptureError::Inactive);
        }
        self.document.validate()?;
        self.active = false;
        Ok(self.document.clone())
    }
    pub fn cancel(&mut self) {
        self.active = false;
        self.document.capture.reports.clear();
        self.document.capture.marks.clear();
        self.bytes = 0;
        self.marked = 0;
    }
}

/// An operation identity. Backends must reject a replaced handle, including stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureHandle {
    pub id: crate::ProfileId,
    pub device: DeviceId,
    pub origin: CaptureOrigin,
}
