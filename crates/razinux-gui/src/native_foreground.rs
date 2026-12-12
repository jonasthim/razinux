use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
use razinux_core::ipc::ForegroundProfile;
use std::time::{Duration, Instant};

const REFRESH: Duration = Duration::from_millis(250);
const MAX_AGE: Duration = Duration::from_secs(1);
const PENDING_REPAINT: Duration = Duration::from_millis(50);

#[derive(Default)]
pub(crate) struct Read {
    request: ConnectionRead<ForegroundProfile, u64>,
    latest: Option<(u64, Instant, ForegroundProfile)>,
}

impl Read {
    pub fn update(&mut self, target: Option<(&ServiceConfig, u64)>, ctx: &eframe::egui::Context) {
        self.request.poll(target.map(|(_, generation)| generation));
        let Some((config, generation)) = target else {
            self.latest = None;
            return;
        };

        if let Some(result) = self.request.take_result(generation) {
            self.latest = Some((
                generation,
                Instant::now(),
                result.unwrap_or(ForegroundProfile::Unavailable),
            ));
        }

        let until_refresh = self
            .latest
            .filter(|(observed, _, _)| *observed == generation)
            .map_or(Duration::ZERO, |(_, at, _)| {
                REFRESH.saturating_sub(at.elapsed())
            });
        if !self.request.pending() && until_refresh.is_zero() {
            self.request
                .start_with(generation, config, "focused-profile", move |client, _| {
                    client
                        .observe_foreground_profile(Some(generation))
                        .map_err(|error| error.to_string())
                });
            ctx.request_repaint_after(PENDING_REPAINT);
        } else {
            ctx.request_repaint_after(if self.request.pending() {
                PENDING_REPAINT
            } else {
                until_refresh
            });
        }
    }

    pub fn status(&self, generation: u64) -> ForegroundProfile {
        match self.latest {
            Some((observed, at, selection)) if observed == generation => {
                if at.elapsed() < MAX_AGE {
                    selection
                } else {
                    ForegroundProfile::Unavailable
                }
            }
            _ => ForegroundProfile::Waiting,
        }
    }
}
