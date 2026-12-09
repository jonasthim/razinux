//! Capture operation ownership and retained, explicitly exported local intent.
use razinux_core::{
    ProfileId,
    backend::{BackendError, DeviceBackend},
    capture::*,
    device::DeviceId,
    workspace::Capture,
};
#[derive(Clone, Copy)]
enum Finish {
    Keep,
    Discard,
}
struct Running {
    handle: CaptureHandle,
    session: CaptureSession,
    started_ms: u64,
    finish: Option<Finish>,
    failure: Option<String>,
}
struct Completed {
    id: ProfileId,
    document: CaptureDocument,
    exported: bool,
}
#[derive(Default)]
pub struct CaptureControl {
    running: Option<Running>,
    completed: Option<Completed>,
    pub error: Option<String>,
}
impl CaptureControl {
    pub fn active(&self) -> bool {
        self.running.is_some()
    }
    pub fn stopping(&self) -> bool {
        self.running.as_ref().is_some_and(|r| r.finish.is_some())
    }
    pub fn has_unsaved(&self) -> bool {
        self.completed.as_ref().is_some_and(|c| !c.exported)
    }
    pub fn completed_id(&self) -> Option<ProfileId> {
        self.completed.as_ref().map(|c| c.id)
    }
    pub fn document(&self) -> Option<&CaptureDocument> {
        self.completed.as_ref().map(|c| &c.document)
    }
    pub fn snapshot(&self) -> Option<&Capture> {
        self.running
            .as_ref()
            .map(|r| r.session.snapshot())
            .or_else(|| self.document().map(|c| &c.capture))
    }
    pub fn origin(&self) -> Option<CaptureOrigin> {
        self.running
            .as_ref()
            .map(|r| r.handle.origin)
            .or_else(|| self.document().map(|c| c.origin))
    }
    pub fn elapsed_ms(&self, now_ms: u64) -> u64 {
        self.running.as_ref().map_or_else(
            || {
                self.snapshot().map_or(0, |c| {
                    c.reports
                        .last()
                        .map_or(0, |r| r.at_ms)
                        .max(c.marks.last().map_or(0, |m| m.at_ms))
                })
            },
            |r| now_ms.saturating_sub(r.started_ms).min(MAX_CAPTURE_MS),
        )
    }
    pub fn start(
        &mut self,
        backend: &mut dyn DeviceBackend,
        device: DeviceId,
        now_ms: u64,
    ) -> Result<(), String> {
        if self.active() {
            return Err("A capture is already active or stopping".into());
        }
        if self.has_unsaved() {
            return Err("Export or discard the previous capture first".into());
        }
        if device.is_nil() {
            return Err("Capture device is invalid".into());
        }
        let handle = backend.start_capture(device).map_err(|e| e.to_string())?;
        let session =
            CaptureSession::new(device, handle.origin).expect("validated requested device");
        let invalid = handle.device != device || handle.id.is_nil();
        self.running = Some(Running {
            handle,
            session,
            started_ms: now_ms,
            finish: invalid.then_some(Finish::Discard),
            failure: invalid.then(|| "Backend returned an invalid capture identity".to_owned()),
        });
        if invalid {
            let error = match self.finish(backend) {
                Ok(()) => "Backend returned an invalid capture identity".to_owned(),
                Err(error) => error,
            };
            return Err(error);
        }
        self.error = None;
        Ok(())
    }
    fn finish(&mut self, backend: &mut dyn DeviceBackend) -> Result<(), String> {
        let running = self.running.as_ref().ok_or("No capture is active")?;
        let Some(disposition) = running.finish else {
            return Ok(());
        };
        match backend.stop_capture(running.handle) {
            Ok(()) | Err(BackendError::Stale) => {}
            Err(error) => {
                let message = running.failure.as_ref().map_or_else(
                    || error.to_string(),
                    |cause| format!("{cause}; capture cleanup: {error}"),
                );
                self.error = Some(message.clone());
                return Err(message);
            }
        }
        let running = self.running.as_mut().expect("capture checked above");
        match disposition {
            Finish::Keep => {
                let document = running.session.stop().map_err(|e| e.to_string())?;
                self.completed = Some(Completed {
                    id: ProfileId::new_v4(),
                    document,
                    exported: false,
                });
            }
            Finish::Discard => running.session.cancel(),
        }
        self.error = self.running.take().and_then(|r| r.failure);
        Ok(())
    }
    fn fail(&mut self, backend: &mut dyn DeviceBackend, cause: String) -> String {
        if let Some(r) = &mut self.running {
            r.failure = Some(cause.clone());
            r.finish = Some(Finish::Keep);
        }
        match self.finish(backend) {
            Ok(()) => cause,
            Err(error) => error,
        }
    }
    pub fn poll(&mut self, backend: &mut dyn DeviceBackend, now_ms: u64) -> Result<(), String> {
        let Some(r) = self.running.as_ref() else {
            return Ok(());
        };
        if r.finish.is_some() {
            return self.finish(backend);
        }
        let Some(elapsed) = now_ms
            .checked_sub(r.started_ms)
            .filter(|time| *time <= MAX_CAPTURE_MS)
        else {
            return Err(self.fail(
                backend,
                "Capture clock moved backwards or exceeded 24 hours".into(),
            ));
        };
        let reports = match backend.poll_capture(r.handle, elapsed, MAX_CAPTURE_POLL) {
            Ok(reports) => reports,
            Err(error) => return Err(self.fail(backend, error.to_string())),
        };
        if reports.len() > MAX_CAPTURE_POLL {
            return Err(self.fail(backend, "Backend exceeded the capture polling limit".into()));
        }
        for report in reports {
            if report.at_ms > elapsed {
                return Err(self.fail(
                    backend,
                    "Backend returned a future capture timestamp".into(),
                ));
            }
            if let Err(error) = self
                .running
                .as_mut()
                .expect("active capture")
                .session
                .append(report)
            {
                return Err(self.fail(backend, error.to_string()));
            }
        }
        Ok(())
    }
    pub fn mark(
        &mut self,
        backend: &mut dyn DeviceBackend,
        now_ms: u64,
        label: &str,
    ) -> Result<(), String> {
        self.poll(backend, now_ms)?;
        let r = self
            .running
            .as_mut()
            .filter(|r| r.finish.is_none())
            .ok_or("No capture is recording")?;
        let result = r
            .session
            .mark(now_ms.saturating_sub(r.started_ms), label)
            .map_err(|e| e.to_string());
        self.error = result.as_ref().err().cloned();
        result
    }
    /// Poll one bounded final batch before keeping a capture. Pending cleanup
    /// is retried without another read; poll failures retain valid observations.
    pub fn stop_at(&mut self, backend: &mut dyn DeviceBackend, now_ms: u64) -> Result<(), String> {
        self.poll(backend, now_ms)?;
        if self.active() {
            self.stop(backend)
        } else {
            Ok(())
        }
    }
    pub fn stop(&mut self, backend: &mut dyn DeviceBackend) -> Result<(), String> {
        let r = self.running.as_mut().ok_or("No capture is active")?;
        if r.finish.is_none() {
            r.finish = Some(Finish::Keep);
        }
        self.finish(backend)
    }
    pub fn cancel(&mut self, backend: &mut dyn DeviceBackend) -> Result<(), String> {
        let r = self.running.as_mut().ok_or("No capture is active")?;
        r.finish = Some(Finish::Discard);
        r.failure = None;
        self.finish(backend)
    }
    pub fn ack_export(&mut self, id: ProfileId) -> bool {
        if let Some(c) = self.completed.as_mut().filter(|c| c.id == id) {
            c.exported = true;
            true
        } else {
            false
        }
    }
    pub fn discard_completed(&mut self) -> Result<(), String> {
        if self.active() {
            return Err("Stop the current capture first".into());
        }
        self.completed = None;
        self.error = None;
        Ok(())
    }
}
