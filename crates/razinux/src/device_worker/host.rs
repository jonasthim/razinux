use super::server::Driver;
use razinux_platform::hid::{ControlToken, DiagnosticSession, discover_naga_controls};
use razinux_protocol::naga_pro::{Query, Response};
use std::path::Path;
#[derive(Default)]
pub(super) struct Hardware {
    session: Option<DiagnosticSession>,
}
impl Driver for Hardware {
    fn parent_state(&self) -> Result<(u32, bool), String> {
        razinux_platform::worker_parent::state().map_err(|e| e.to_string())
    }
    fn open(&mut self, expected: &ControlToken, runtime: &Path) -> Result<(), String> {
        if razinux_platform::hid::current_user_id() == 0 {
            return Err("Device workers must run as the ordinary desktop user".into());
        }
        let candidates = discover_naga_controls()
            .map_err(|e| format!("Cannot rediscover control interface: {e}"))?;
        let candidate = candidates
            .iter()
            .find(|c| c.token() == *expected)
            .ok_or("Selected Naga interface generation changed; rediscover before opening")?;
        self.session = Some(
            DiagnosticSession::open(candidate, runtime)
                .map_err(|e| format!("Cannot open selected control interface: {e:?}"))?,
        );
        Ok(())
    }
    fn query(&mut self, query: Query) -> Result<Response, String> {
        self.session
            .as_mut()
            .ok_or("Device session is not open")?
            .query(query)
            .map_err(|e| format!("Getter failed: {e:?}"))
    }
}
