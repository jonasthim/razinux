use super::{Client, workspace::error};
use razinux_core::{
    audio_inventory::{
        PlaybackObservation, supports_usb_leviathan_stereo, supports_usb_playback_equalizer,
    },
    inventory::UsbParent,
    ipc::{ErrorCode, MAX_FRAME, RequestBody, Response, ResponseBody, VERSION},
};
use std::{
    io,
    sync::{Arc, Mutex, TryLockError},
    time::Duration,
};

pub(super) const OBSERVE_TIMEOUT: Duration = Duration::from_secs(8);
type Failure = (ErrorCode, String);
type Provider = dyn Fn() -> io::Result<PlaybackObservation> + Send + Sync;

#[derive(Clone, Default)]
pub(super) struct Access(Option<Arc<Mutex<Box<Provider>>>>);

impl Access {
    pub(super) fn with_provider(
        provider: impl Fn() -> io::Result<PlaybackObservation> + Send + Sync + 'static,
    ) -> Self {
        Self(Some(Arc::new(Mutex::new(Box::new(provider)))))
    }

    fn sample(&self) -> Result<PlaybackObservation, Failure> {
        let Some(provider) = &self.0 else {
            return Err((
                ErrorCode::Unavailable,
                "Playback discovery is unavailable".into(),
            ));
        };
        let read = match provider.try_lock() {
            Ok(read) => read,
            Err(TryLockError::WouldBlock) => {
                return Err((
                    ErrorCode::Busy,
                    "Playback discovery is already in progress".into(),
                ));
            }
            Err(TryLockError::Poisoned(_)) => {
                return Err((ErrorCode::Unavailable, "Playback discovery failed".into()));
            }
        };
        match read() {
            Ok(observation) if observation.is_valid() => Ok(observation),
            Ok(_) => Err((
                ErrorCode::Unavailable,
                "Invalid PipeWire playback observation".into(),
            )),
            Err(failure) => Err((ErrorCode::Unavailable, failure.to_string())),
        }
    }

    pub(super) fn check_equalizer_target(
        &self,
        device: &UsbParent,
        graph_cookie: u32,
        serial: u64,
    ) -> Result<(), Failure> {
        if !supports_usb_playback_equalizer(device) {
            return Err((
                ErrorCode::InvalidRequest,
                "This USB device has no mapped playback equaliser".into(),
            ));
        }
        if !self
            .sample()?
            .contains_usb_equalizer_target(device, graph_cookie, serial)
        {
            return Err((
                ErrorCode::Unavailable,
                "The selected stereo sink or USB connection changed".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn check_leviathan_target(
        &self,
        device: &UsbParent,
        graph_cookie: u32,
        serial: u64,
    ) -> Result<(), Failure> {
        if !supports_usb_leviathan_stereo(device) {
            return Err((
                ErrorCode::InvalidRequest,
                "This USB device has no mapped Leviathan stereo path".into(),
            ));
        }
        if !self
            .sample()?
            .contains_usb_leviathan_target(device, graph_cookie, serial)
        {
            return Err((
                ErrorCode::Unavailable,
                "The selected stereo sink or USB connection changed".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn observe(&self, request_id: u64) -> ResponseBody {
        let observation = match self.sample() {
            Ok(observation) => observation,
            Err((code, message)) => return error(code, message),
        };
        let response = Response {
            version: VERSION,
            request_id,
            body: ResponseBody::AudioPlaybackObserved(observation),
        };
        if serde_json::to_vec(&response).is_ok_and(|bytes| bytes.len() <= MAX_FRAME) {
            response.body
        } else {
            error(
                ErrorCode::Unavailable,
                "Playback observation exceeds the session response limit",
            )
        }
    }
}

impl Client {
    pub fn observe_audio_playback(&mut self) -> io::Result<PlaybackObservation> {
        // The native provider gives pw-dump five seconds, plus the normal reply budget.
        match self.request_with_budget(RequestBody::AudioPlaybackObserve, OBSERVE_TIMEOUT)? {
            ResponseBody::AudioPlaybackObserved(observation) if observation.is_valid() => {
                Ok(observation)
            }
            _ => self.reject("Invalid playback observation response"),
        }
    }
}
