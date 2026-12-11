use super::{Client, FRAME_TIMEOUT};
use razinux_core::{
    ProfileId,
    ipc::{MacroPlaybackPhase, RequestBody, ResponseBody},
};
use std::io;

impl Client {
    /// Start one run of a macro from the exact saved generation on this connection.
    pub fn start_macro_playback(
        &mut self,
        macro_id: ProfileId,
        generation: u64,
        consent: bool,
    ) -> io::Result<ProfileId> {
        match self.request_with_budget(
            RequestBody::MacroPlaybackStart {
                macro_id,
                generation,
                consent,
            },
            FRAME_TIMEOUT,
        )? {
            ResponseBody::MacroPlaybackStarted { job } if !job.is_nil() => Ok(job),
            _ => self.reject("Invalid macro playback start acknowledgement"),
        }
    }

    pub fn poll_macro_playback(&mut self, job: ProfileId) -> io::Result<MacroPlaybackPhase> {
        self.playback_status(RequestBody::MacroPlaybackPoll { job }, job)
    }

    pub fn stop_macro_playback(&mut self, job: ProfileId) -> io::Result<MacroPlaybackPhase> {
        self.playback_status(RequestBody::MacroPlaybackStop { job }, job)
    }

    fn playback_status(
        &mut self,
        request: RequestBody,
        expected: ProfileId,
    ) -> io::Result<MacroPlaybackPhase> {
        match self.request_with_budget(request, FRAME_TIMEOUT)? {
            ResponseBody::MacroPlaybackStatus { job, phase } if job == expected => Ok(phase),
            _ => self.reject("Macro playback response does not match the owned run"),
        }
    }
}
