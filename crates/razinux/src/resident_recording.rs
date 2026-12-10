//! Production service port: fixed ordinary-user CLI workers, frozen selections.
use crate::input_worker::{self, RecorderInput, RecorderRead};
use razinux_platform::{input_capture::CaptureRead, input_sources::InputSource};
use razinux_service::{
    isolated_worker::WorkerPool,
    recording::{Driver, Frame, Provider, Read, Sample, Source},
};
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};
pub struct NativeProvider {
    executable: PathBuf,
    pool: WorkerPool,
}
impl NativeProvider {
    /// Only the service startup path supplies its own trusted fixed executable.
    pub fn new(executable: &Path) -> io::Result<Self> {
        Ok(Self {
            executable: executable.to_owned(),
            pool: WorkerPool::new(8)?,
        })
    }
}
struct Selected {
    metadata: InputSource,
    executable: PathBuf,
    pool: WorkerPool,
}
struct Capture(RecorderInput);
impl Provider for NativeProvider {
    fn sources(&self, cancel: &AtomicBool) -> io::Result<Vec<Box<dyn Source>>> {
        let inventory = input_worker::capture_sources(
            &self.executable,
            &self.pool,
            Duration::from_secs(1),
            cancel,
        )?;
        Ok(inventory
            .sources
            .into_iter()
            .map(|metadata| {
                Box::new(Selected {
                    metadata,
                    executable: self.executable.clone(),
                    pool: self.pool.clone(),
                }) as Box<dyn Source>
            })
            .collect())
    }
}
impl Source for Selected {
    fn path(&self) -> &[u8] {
        &self.metadata.selection.path
    }
    fn name(&self) -> Option<&[u8]> {
        self.metadata.name.as_deref()
    }
    fn open(self: Box<Self>, cancel: &AtomicBool) -> io::Result<Box<dyn Driver>> {
        let generation = razinux_core::ProfileId::new_v4().to_string();
        Ok(Box::new(Capture(RecorderInput::spawn(
            &self.executable,
            &self.pool,
            &generation,
            self.metadata.selection,
            razinux_service::recording::ADMISSION_TIMEOUT,
            cancel,
        )?)))
    }
}
impl Driver for Capture {
    fn poll(&mut self, until: Instant, cancel: &AtomicBool) -> io::Result<Read> {
        self.0
            .poll_before(
                until.min(Instant::now() + Duration::from_millis(500)),
                cancel,
            )
            .map(convert)
    }
    fn clock_us(&mut self, cancel: &AtomicBool) -> io::Result<u64> {
        if cancel.load(std::sync::atomic::Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "Recording cancelled",
            ));
        }
        razinux_platform::input_capture::monotonic_time_us()
    }
}
/// Preserve raw Linux fields; the service validates keys/buttons and raw relative frames.
#[doc(hidden)]
pub fn convert(value: RecorderRead) -> Read {
    match value {
        RecorderRead::Waiting(_) => Read::Waiting,
        RecorderRead::Started { at_us } => Read::Started { at_us },
        RecorderRead::Input(CaptureRead::Pending { partial_frame }) => {
            Read::Pending { partial_frame }
        }
        RecorderRead::Input(CaptureRead::Frame(frame)) => Read::Frame(Frame {
            report_at_us: frame.report_at_us,
            samples: frame
                .events
                .into_iter()
                .map(|s| Sample {
                    at_us: s.at_us,
                    event_type: s.event_type,
                    code: s.code,
                    value: s.value,
                })
                .collect(),
        }),
        RecorderRead::Input(
            CaptureRead::Lost(_) | CaptureRead::Ended { .. } | CaptureRead::Closed,
        ) => Read::Ended,
    }
}
