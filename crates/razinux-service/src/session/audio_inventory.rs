use super::{Client, workspace::error};
use razinux_core::{
    audio_inventory::PlaybackObservation,
    ipc::{ErrorCode, MAX_FRAME, RequestBody, Response, ResponseBody, VERSION},
};
use std::{
    io,
    sync::{Arc, Mutex, TryLockError},
    time::Duration,
};

type Provider = dyn Fn() -> io::Result<PlaybackObservation> + Send + Sync;

#[derive(Clone, Default)]
pub(super) struct Access(Option<Arc<Mutex<Box<Provider>>>>);

impl Access {
    pub(super) fn with_provider(
        provider: impl Fn() -> io::Result<PlaybackObservation> + Send + Sync + 'static,
    ) -> Self {
        Self(Some(Arc::new(Mutex::new(Box::new(provider)))))
    }

    pub(super) fn observe(&self, request_id: u64) -> ResponseBody {
        let Some(provider) = &self.0 else {
            return error(ErrorCode::Unavailable, "Playback discovery is unavailable");
        };
        let read = match provider.try_lock() {
            Ok(read) => read,
            Err(TryLockError::WouldBlock) => {
                return error(ErrorCode::Busy, "Playback discovery is already in progress");
            }
            Err(TryLockError::Poisoned(_)) => {
                return error(ErrorCode::Unavailable, "Playback discovery failed");
            }
        };
        let observation = match read() {
            Ok(observation) if observation.is_valid() => observation,
            Ok(_) => {
                return error(
                    ErrorCode::Unavailable,
                    "Invalid PipeWire playback observation",
                );
            }
            Err(failure) => return error(ErrorCode::Unavailable, failure),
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
        match self.request_with_budget(RequestBody::AudioPlaybackObserve, Duration::from_secs(8))? {
            ResponseBody::AudioPlaybackObserved(observation) if observation.is_valid() => {
                Ok(observation)
            }
            _ => self.reject("Invalid playback observation response"),
        }
    }
}
