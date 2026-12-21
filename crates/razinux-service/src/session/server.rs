use super::{
    FRAME_TIMEOUT, MAX_CLIENTS,
    deadline::Deadline,
    endpoint::{Endpoint, peer},
};
use crate::wire::{read_message, write_message};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbParent},
    ipc::*,
};
use std::{
    io::{self, Write},
    os::{fd::AsFd, unix::net::UnixStream},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
    time::Instant,
};
#[derive(Clone)]
pub struct Shutdown {
    stopped: Arc<AtomicBool>,
    wake: Arc<UnixStream>,
    active: Arc<AtomicUsize>,
    admission: Arc<Mutex<()>>,
}
impl Shutdown {
    pub fn stop(&self) -> io::Result<()> {
        if self.stopped.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        let mut wake = &*self.wake;
        match wake.write(&[1]) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(()),
            Err(e) => Err(e),
        }
    }
    fn admit(&self) -> Option<Lease> {
        let _admission = self
            .admission
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if self.stopped.load(Ordering::Acquire) {
            return None;
        }
        self.active.fetch_add(1, Ordering::AcqRel);
        Some(Lease(self.active.clone()))
    }
    fn shutdown_idle(&self, background_idle: impl FnOnce() -> bool) -> io::Result<bool> {
        let _admission = self
            .admission
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if self.stopped.load(Ordering::Acquire)
            || self.active_connections() != 1
            || !background_idle()
        {
            return Ok(false);
        }
        self.stop().map(|()| true)
    }
    pub fn active_connections(&self) -> usize {
        self.active.load(Ordering::Acquire)
    }
}
struct Lease(Arc<AtomicUsize>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}
pub struct Server {
    // Stop owned discovery before releasing the endpoint for another service.
    _inventory_monitor: Option<crate::inventory::Monitor>,
    foreground: Option<super::foreground::Monitor>,
    inventory: super::inventory::Access,
    audio_inventory: super::audio_inventory::Access,
    equalizer: super::equalizer::Access,
    recording: super::recording::Access,
    playback: super::playback::Access,
    dpi: super::dpi::Access,
    // The workspace lock must be released before another listener can bind.
    workspace: Option<Arc<super::workspace::Store>>,
    endpoint: Endpoint,
    stop: Shutdown,
    wake: UnixStream,
    instance: ProfileId,
    started: Instant,
}
impl Server {
    pub fn bind(runtime: &Path) -> io::Result<Self> {
        let endpoint = Endpoint::bind(runtime)?;
        let (send, wake) = UnixStream::pair()?;
        send.set_nonblocking(true)?;
        wake.set_nonblocking(true)?;
        Ok(Self {
            _inventory_monitor: None,
            foreground: None,
            dpi: super::dpi::Access::default(),
            inventory: super::inventory::Access::new(crate::inventory::Reader::disabled()),
            audio_inventory: super::audio_inventory::Access::default(),
            equalizer: super::equalizer::Access::default(),
            recording: super::recording::Access::default(),
            playback: super::playback::Access::default(),
            endpoint,
            stop: Shutdown {
                stopped: Arc::new(AtomicBool::new(false)),
                wake: Arc::new(send),
                active: Arc::new(AtomicUsize::new(0)),
                admission: Arc::new(Mutex::new(())),
            },
            wake,
            instance: ProfileId::new_v4(),
            started: Instant::now(),
            workspace: None,
        })
    }
    pub fn bind_state(runtime: &Path, state: &Path) -> io::Result<Self> {
        let mut server = Self::bind(runtime)?;
        let (owner, repository) = super::state::Owner::open(state)?;
        server.workspace = Some(Arc::new(super::workspace::Store::owned(repository, owner)));
        Ok(server)
    }
    pub fn with_workspace(mut self, repository: crate::workspace_repository::Repository) -> Self {
        self.workspace = Some(Arc::new(super::workspace::Store::new(repository)));
        self
    }
    /// The reader returns its latest sample without blocking and stops observing when disabled.
    pub fn with_foreground_reader(
        mut self,
        reader: impl FnMut(bool) -> super::ForegroundSample + Send + 'static,
    ) -> io::Result<Self> {
        let workspace = self
            .workspace
            .clone()
            .ok_or_else(|| io::Error::other("Foreground observation requires a workspace"))?;
        self.foreground = Some(super::foreground::Monitor::start(workspace, reader)?);
        Ok(self)
    }
    pub fn with_inventory(mut self, monitor: crate::inventory::Monitor) -> Self {
        self.inventory = super::inventory::Access::new(monitor.reader());
        self._inventory_monitor = Some(monitor);
        self
    }
    /// The provider observes one graph and returns within the client request budget.
    pub fn with_audio_playback_reader(
        mut self,
        reader: impl Fn() -> io::Result<razinux_core::audio_inventory::PlaybackObservation>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.audio_inventory = super::audio_inventory::Access::with_provider(reader);
        self
    }
    /// The provider reports when the filter loads and reaps its child before returning.
    pub fn with_equalizer_route(
        mut self,
        provider: impl Fn(
            EqualizerRouteRequest,
            Option<UsbParent>,
            &AtomicBool,
            &dyn Fn(),
        ) -> io::Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.equalizer = self.equalizer.with_provider(provider);
        self
    }
    pub fn with_leviathan_stereo_route(
        mut self,
        provider: impl Fn(
            LeviathanStereoRouteRequest,
            Option<UsbParent>,
            &AtomicBool,
            &dyn Fn(),
        ) -> io::Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.equalizer = self.equalizer.with_leviathan_provider(provider);
        self
    }
    /// The provider must honour cancellation and bound its hardware I/O.
    pub fn with_dpi_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<DpiObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.reader = Some(Arc::new(reader));
        self
    }
    pub fn with_naga_button_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::NagaButtonObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.buttons = Some(Arc::new(reader));
        self
    }
    #[cfg(feature = "viper-button-read-lab")]
    pub fn with_viper_button_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::ViperButtonObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.viper_buttons = Some(Arc::new(reader));
        self
    }

    #[cfg(feature = "viper-button-write-lab")]
    pub fn with_viper_button_applier(
        mut self,
        apply: impl Fn(
            &razinux_core::inventory::UsbConnection,
            razinux_core::ipc::ViperButtonEdit,
            &AtomicBool,
        ) -> razinux_core::ipc::ViperButtonApplyOutcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.viper_button_applier = Some(Arc::new(apply));
        self
    }

    pub fn with_naga_sideplate_reader(
        mut self,
        reader: impl Fn(&razinux_core::inventory::UsbConnection, &AtomicBool) -> Result<u8, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.sideplate = Some(Arc::new(reader));
        self
    }

    pub fn with_naga_receiver_link_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            razinux_core::ipc::NagaReceiverRead,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::NagaReceiverObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.receiver_link = Some(Arc::new(reader));
        self
    }

    pub fn with_naga_identity_reader(
        mut self,
        reader: impl Fn(&UsbConnection, &AtomicBool) -> Result<NagaIdentityKey, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.identity = Some(Arc::new(reader));
        self
    }

    pub fn with_naga_connection_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<NagaConnectionObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.connection = Some(Arc::new(reader));
        self
    }

    pub fn with_naga_battery_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::NagaBatteryObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.battery = Some(Arc::new(reader));
        self
    }

    pub fn with_naga_power_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::NagaPowerObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.power = Some(Arc::new(reader));
        self
    }

    pub fn with_naga_onboard_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::NagaOnboardObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.onboard = Some(Arc::new(reader));
        self
    }
    pub fn with_naga_lighting_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::NagaLightingObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.lighting = Some(Arc::new(reader));
        self
    }
    pub fn with_naga_effects_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::NagaEffectsObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.effects = Some(Arc::new(reader));
        self
    }
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    pub fn with_wheel_lighting_trial(
        mut self,
        run: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::ipc::wheel_lighting_trial::Request,
            &AtomicBool,
        ) -> razinux_core::ipc::wheel_lighting_trial::Outcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.wheel_lighting_trial = Some(Arc::new(run));
        self
    }
    pub fn with_naga_sensor_reader(
        mut self,
        reader: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::NagaSensorObservation, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.sensor = Some(Arc::new(reader));
        self
    }
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    pub fn with_dpi_applier(
        mut self,
        apply: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::ipc::DpiApplyDraft,
            &AtomicBool,
        ) -> razinux_core::ipc::DpiApplyOutcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.applier = Some(Arc::new(apply));
        self
    }
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    pub fn with_onboard_applier(
        mut self,
        apply: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::ipc::OnboardApplyDraft,
            &AtomicBool,
        ) -> razinux_core::ipc::OnboardApplyOutcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.onboard_applier = Some(Arc::new(apply));
        self
    }
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    pub fn with_polling_applier(
        mut self,
        apply: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::ipc::PollingApplyDraft,
            &AtomicBool,
        ) -> razinux_core::ipc::PollingApplyOutcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.polling_applier = Some(Arc::new(apply));
        self
    }
    #[cfg(feature = "naga-side-button-editor")]
    pub fn with_side_button_applier(
        mut self,
        apply: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::ipc::SideButtonApplyDraft,
            &AtomicBool,
        ) -> razinux_core::ipc::SideButtonApplyOutcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.side_button_applier = Some(Arc::new(apply));
        self
    }

    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    pub fn with_keyboard_slot_lab(
        mut self,
        provider: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::ipc::keyboard_slot::Request,
            &AtomicBool,
        ) -> Result<razinux_core::ipc::keyboard_slot::Outcome, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.keyboard_slots = Some(Arc::new(provider));
        self
    }

    #[cfg(feature = "naga-power-write-lab")]
    pub fn with_power_applier(
        mut self,
        apply: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::ipc::PowerApplyDraft,
            &AtomicBool,
        ) -> razinux_core::ipc::PowerApplyOutcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.power_applier = Some(Arc::new(apply));
        self
    }
    #[cfg(feature = "naga-lighting-editor")]
    pub fn with_lighting_applier(
        mut self,
        apply: impl Fn(
            &razinux_core::inventory::UsbConnection,
            &razinux_core::ipc::LightingApplyDraft,
            &AtomicBool,
        ) -> razinux_core::ipc::LightingApplyOutcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.lighting_applier = Some(Arc::new(apply));
        self
    }

    #[cfg(feature = "naga-lighting-editor")]
    pub fn with_lighting_previewer(
        mut self,
        preview: impl Fn(
            &razinux_core::inventory::UsbConnection,
            razinux_core::ipc::LightingPreviewEffect,
            &AtomicBool,
        ) -> razinux_core::ipc::LightingPreviewOutcome
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.dpi.lighting_previewer = Some(Arc::new(preview));
        self
    }

    pub fn socket_path(&self) -> PathBuf {
        self.endpoint.display()
    }
    pub fn with_recording(mut self, provider: Arc<dyn crate::recording::Provider>) -> Self {
        self.recording = super::recording::Access::new(provider);
        self
    }
    /// The provider owns its output and must stop and release it within a bounded time.
    pub fn with_macro_playback(
        mut self,
        provider: impl Fn(
            ProfileId,
            razinux_core::workspace::Macro,
            &super::PlaybackCancel,
        ) -> Result<super::PlaybackOutcome, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.playback.set_macros(provider);
        self
    }

    pub fn with_saved_text_playback(
        mut self,
        provider: impl Fn(
            razinux_core::ProfileId,
            String,
            &super::PlaybackCancel,
        ) -> Result<super::PlaybackOutcome, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.playback.set_text(provider);
        self
    }
    pub fn shutdown_handle(&self) -> Shutdown {
        self.stop.clone()
    }
    pub fn run(self) -> io::Result<()> {
        let mut workers: Vec<JoinHandle<()>> = vec![];
        let result = (|| {
            while !self.stop.stopped.load(Ordering::Acquire) {
                let mut fds = [
                    PollFd::new(self.endpoint.listener.as_fd(), PollFlags::POLLIN),
                    PollFd::new(self.wake.as_fd(), PollFlags::POLLIN),
                ];
                match poll(&mut fds, PollTimeout::NONE) {
                    Ok(_) => {}
                    Err(nix::errno::Errno::EINTR) => continue,
                    Err(e) => return Err(e.into()),
                }
                if self.stop.stopped.load(Ordering::Acquire) {
                    break;
                }
                let mut index = 0;
                while index < workers.len() {
                    if workers[index].is_finished() {
                        workers
                            .swap_remove(index)
                            .join()
                            .map_err(|_| io::Error::other("Session worker panicked"))?;
                    } else {
                        index += 1;
                    }
                }
                let (stream, _) = match self.endpoint.listener.accept() {
                    Ok(pair) => pair,
                    Err(e)
                        if matches!(
                            e.kind(),
                            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                        ) =>
                    {
                        continue;
                    }
                    Err(e) => return Err(e),
                };
                if peer(&stream).is_err() || workers.len() >= MAX_CLIENTS {
                    continue;
                }
                let Some(lease) = self.stop.admit() else {
                    break;
                };
                let stop = self.stop.clone();
                let instance = self.instance;
                let started = self.started;
                let workspace = self.workspace.clone();
                let inventory = self.inventory.clone();
                let audio_inventory = self.audio_inventory.clone();
                let equalizer = self.equalizer.clone();
                let foreground = self.foreground.as_ref().map(|monitor| monitor.access());
                let recording = self.recording.clone();
                let playback = self.playback.clone();
                let dpi = self.dpi.clone();
                workers.push(
                    thread::Builder::new()
                        .name("razinux-session-peer".into())
                        .spawn(move || {
                            let _lease = lease;
                            serve(
                                stream,
                                stop,
                                instance,
                                started,
                                workspace,
                                inventory,
                                audio_inventory,
                                equalizer,
                                foreground,
                                recording,
                                playback,
                                dpi,
                            );
                        })?,
                );
            }
            Ok(())
        })();
        let _ = self.stop.stop();
        join_workers(workers)?;
        result
    }
}
fn join_workers(workers: Vec<JoinHandle<()>>) -> io::Result<()> {
    let mut failed = false;
    for worker in workers {
        if worker.join().is_err() {
            failed = true;
        }
    }
    if failed {
        Err(io::Error::other("Session worker panicked"))
    } else {
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)] // Each access port has separate per-peer ownership.
fn serve(
    mut stream: UnixStream,
    stop: Shutdown,
    instance: ProfileId,
    started: Instant,
    workspace: Option<Arc<super::workspace::Store>>,
    inventory: super::inventory::Access,
    audio_inventory: super::audio_inventory::Access,
    equalizer: super::equalizer::Access,
    foreground: Option<super::foreground::Access>,
    recording: super::recording::Access,
    playback_access: super::playback::Access,
    dpi_access: super::dpi::Access,
) {
    let mut dpi = super::dpi::Session::default();
    let mut recording = super::recording::Session::new(recording);
    let mut inventory_reads = super::inventory::Session::new(inventory.clone());
    let workspace_ready = workspace.is_some();
    let workspace_directory = workspace.as_ref().and_then(|w| w.identity());
    let mut playback =
        super::playback::Session::new(playback_access, workspace.clone(), stop.stopped.clone());
    let mut transfers = super::workspace::Session::new(workspace);
    let mut maintenance_peer = true;
    while !stop.stopped.load(Ordering::Acquire) {
        let until = recording.frame_deadline(Instant::now() + FRAME_TIMEOUT);
        let request = match read_message::<Request>(&mut Deadline::until(&mut stream, until)) {
            Ok(Some(r)) => r,
            _ => return,
        };
        // Expiry, completion or cancellation may remove a live capture during
        // dispatch. Preserve only that active operation's earlier budget.
        let recording_until = recording.live().then_some(until);
        let now = Instant::now();
        recording.expire(now);
        transfers.expire(now);
        inventory_reads.expire(now);
        maintenance_peer &= matches!(
            request.body,
            RequestBody::Status | RequestBody::Ping | RequestBody::ShutdownIdle { .. }
        );
        let shutdown = request.version == VERSION && matches!(request.body, RequestBody::Shutdown);
        let body = if request.version != VERSION {
            ResponseBody::Error {
                code: ErrorCode::UnsupportedVersion,
                message: "Unsupported session protocol version".into(),
            }
        } else if recording.live()
            && !matches!(
                &request.body,
                RequestBody::Ping
                    | RequestBody::Status
                    | RequestBody::Shutdown
                    | RequestBody::RecordingSources {}
                    | RequestBody::RecordingSource { .. }
                    | RequestBody::RecordingStart { .. }
                    | RequestBody::RecordingStop { .. }
                    | RequestBody::RecordingPoll { .. }
                    | RequestBody::RecordingChunk { .. }
                    | RequestBody::RecordingCancel { .. }
            )
        {
            // SQLite, inventory and other unrelated work cannot occupy the
            // socket owner while it must retire a live input by its deadline.
            recording.reject_unrelated()
        } else if playback.live()
            && !matches!(
                &request.body,
                RequestBody::Ping
                    | RequestBody::Status
                    | RequestBody::Shutdown
                    | RequestBody::MacroPlaybackStart { .. }
                    | RequestBody::SavedTextPlaybackStart { .. }
                    | RequestBody::MacroPlaybackPoll { .. }
                    | RequestBody::MacroPlaybackStop { .. }
            )
        {
            super::workspace::error(
                ErrorCode::Busy,
                "Stop playback before starting another operation on this connection",
            )
        } else {
            match request.body {
                RequestBody::AudioPlaybackObserve => audio_inventory.observe(request.request_id),
                RequestBody::EqualizerRouteStart { request, consent } => {
                    equalizer.start(request, consent)
                }
                RequestBody::UsbEqualizerRouteStart {
                    device,
                    request,
                    consent,
                } => equalizer.start_for_usb(&audio_inventory, &device, request, consent),
                RequestBody::LeviathanStereoRouteStart { request, consent } => {
                    equalizer.start_leviathan(request, consent)
                }
                RequestBody::UsbLeviathanStereoRouteStart {
                    device,
                    request,
                    consent,
                } => equalizer.start_leviathan_for_usb(&audio_inventory, &device, request, consent),
                RequestBody::EqualizerRouteObserve => equalizer.observe(),
                RequestBody::EqualizerRouteStop { job } => equalizer.stop(job),
                RequestBody::ForegroundProfileObserve { generation } => {
                    ResponseBody::ForegroundProfileObserved(
                        foreground
                            .as_ref()
                            .map_or(ForegroundProfile::Unavailable, |access| {
                                access.observe_profile(generation)
                            }),
                    )
                }
                RequestBody::ForegroundWheelBrowsingObserve { generation } => {
                    ResponseBody::ForegroundWheelBrowsingObserved(
                        foreground
                            .as_ref()
                            .map_or(ForegroundWheelBrowsing::Unavailable, |access| {
                                access.observe_wheel_browsing(generation)
                            }),
                    )
                }
                RequestBody::MacroPlaybackStart {
                    macro_id,
                    generation,
                    consent,
                } => playback.start(macro_id, generation, consent),
                RequestBody::SavedTextPlaybackStart {
                    assignment,
                    generation,
                    consent,
                } => playback.start_text(assignment, generation, consent),
                RequestBody::MacroPlaybackPoll { job } => playback.status(job, false),
                RequestBody::MacroPlaybackStop { job } => playback.status(job, true),
                RequestBody::DpiReadStart { connection } => {
                    dpi.start(connection, &inventory.reader, dpi_access.reader.as_ref())
                }
                RequestBody::DpiReadPoll { connection, job } => {
                    dpi.poll(connection, job, &inventory.reader)
                }
                RequestBody::NagaButtonReadStart { connection } => {
                    dpi.start_buttons(connection, &inventory.reader, dpi_access.buttons.as_ref())
                }
                RequestBody::NagaButtonReadPoll { connection, job } => {
                    dpi.poll_buttons(connection, job, &inventory.reader)
                }
                #[cfg(feature = "viper-button-read-lab")]
                RequestBody::ViperButtonReadStart { connection } => dpi.start_viper_buttons(
                    connection,
                    &inventory.reader,
                    dpi_access.viper_buttons.as_ref(),
                ),
                #[cfg(feature = "viper-button-read-lab")]
                RequestBody::ViperButtonReadPoll { connection, job } => {
                    dpi.poll_viper_buttons(connection, job, &inventory.reader)
                }
                #[cfg(feature = "viper-button-write-lab")]
                RequestBody::ViperButtonApplyCapability { connection } => {
                    ResponseBody::ViperButtonApplyCapability {
                        connection,
                        enabled: dpi_access.viper_button_applier.is_some()
                            && inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .is_ok_and(|target| target.supports_viper_button_lab_read()),
                    }
                }
                #[cfg(feature = "viper-button-write-lab")]
                RequestBody::ViperButtonApplyStart { connection, edit } => dpi
                    .start_viper_button_apply(
                        connection,
                        edit,
                        &inventory.reader,
                        dpi_access.viper_button_applier.as_ref(),
                    ),
                #[cfg(feature = "viper-button-write-lab")]
                RequestBody::ViperButtonApplyPoll { connection, job } => {
                    dpi.poll_viper_button_apply(connection, job, &inventory.reader)
                }
                RequestBody::NagaSideplateReadStart { connection } => dpi.start_sideplate(
                    connection,
                    &inventory.reader,
                    dpi_access.sideplate.as_ref(),
                ),
                RequestBody::NagaSideplateReadPoll { connection, job } => {
                    dpi.poll_sideplate(connection, job, &inventory.reader)
                }
                RequestBody::NagaReceiverLinkReadStart { connection, read } => dpi
                    .start_receiver_link_read(
                        connection,
                        read,
                        &inventory.reader,
                        dpi_access.receiver_link.as_ref(),
                    ),
                RequestBody::NagaReceiverLinkReadPoll { connection, job } => {
                    dpi.poll_receiver_link_read(connection, job, &inventory.reader)
                }
                RequestBody::NagaIdentityReadStart { connection } => dpi.start_identity_read(
                    connection,
                    &inventory.reader,
                    dpi_access.identity.as_ref(),
                ),
                RequestBody::NagaIdentityReadPoll { connection, job } => {
                    dpi.poll_identity_read(connection, job, &inventory.reader)
                }
                RequestBody::NagaConnectionReadStart { pair } => dpi.start_connection_read(
                    pair,
                    &inventory.reader,
                    dpi_access.connection.as_ref(),
                ),
                RequestBody::NagaConnectionReadPoll { pair, job } => {
                    dpi.poll_connection_read(pair, job, &inventory.reader)
                }
                RequestBody::NagaBatteryReadStart { connection } => dpi.start_battery_read(
                    connection,
                    &inventory.reader,
                    dpi_access.battery.as_ref(),
                ),
                RequestBody::NagaBatteryReadPoll { connection, job } => {
                    dpi.poll_battery_read(connection, job, &inventory.reader)
                }
                RequestBody::NagaPowerReadStart { connection } => {
                    dpi.start_power_read(connection, &inventory.reader, dpi_access.power.as_ref())
                }
                RequestBody::NagaPowerReadPoll { connection, job } => {
                    dpi.poll_power_read(connection, job, &inventory.reader)
                }
                RequestBody::NagaOnboardReadStart { connection } => dpi.start_onboard_read(
                    connection,
                    &inventory.reader,
                    dpi_access.onboard.as_ref(),
                ),
                RequestBody::NagaOnboardReadPoll { connection, job } => {
                    dpi.poll_onboard_read(connection, job, &inventory.reader)
                }
                RequestBody::NagaLightingReadStart { connection } => {
                    dpi.start_lighting(connection, &inventory.reader, dpi_access.lighting.as_ref())
                }
                RequestBody::NagaLightingReadPoll { connection, job } => {
                    dpi.poll_lighting(connection, job, &inventory.reader)
                }
                RequestBody::NagaEffectsReadStart { connection } => {
                    dpi.start_effects(connection, &inventory.reader, dpi_access.effects.as_ref())
                }
                RequestBody::NagaEffectsReadPoll { connection, job } => {
                    dpi.poll_effects(connection, job, &inventory.reader)
                }
                #[cfg(feature = "naga-wired-wheel-lighting-trial")]
                RequestBody::WheelLightingTrialStart {
                    connection,
                    request,
                } => dpi.start_wheel_lighting_trial(
                    connection,
                    request,
                    &inventory.reader,
                    dpi_access.wheel_lighting_trial.as_ref(),
                ),
                #[cfg(feature = "naga-wired-wheel-lighting-trial")]
                RequestBody::WheelLightingTrialPoll { connection, job } => {
                    dpi.poll_wheel_lighting_trial(connection, job, &inventory.reader)
                }
                RequestBody::NagaSensorReadStart { connection } => {
                    dpi.start_sensor(connection, &inventory.reader, dpi_access.sensor.as_ref())
                }
                RequestBody::NagaSensorReadPoll { connection, job } => {
                    dpi.poll_sensor(connection, job, &inventory.reader)
                }
                #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
                RequestBody::DpiApplyCapability { connection } => {
                    ResponseBody::DpiApplyCapability {
                        connection,
                        scope: dpi_access.applier.as_ref().and_then(|_| {
                            inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .ok()
                                .and_then(|target| super::dpi::apply::apply_scope(&target))
                        }),
                    }
                }
                #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
                RequestBody::DpiApplyStart { connection, draft } => dpi.start_apply(
                    connection,
                    draft,
                    &inventory.reader,
                    dpi_access.applier.as_ref(),
                ),
                #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
                RequestBody::DpiApplyPoll { connection, job } => {
                    dpi.poll_apply(connection, job, &inventory.reader)
                }
                #[cfg(feature = "naga-onboard-profile-write-lab")]
                RequestBody::OnboardApplyCapability { connection } => {
                    ResponseBody::OnboardApplyCapability {
                        connection,
                        enabled: dpi_access.onboard_applier.is_some()
                            && inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .is_ok_and(|target| target.is_naga_onboard_lab_connection()),
                    }
                }
                #[cfg(feature = "naga-onboard-profile-write-lab")]
                RequestBody::OnboardApplyStart { connection, draft } => dpi.start_onboard_apply(
                    connection,
                    draft,
                    &inventory.reader,
                    dpi_access.onboard_applier.as_ref(),
                ),
                #[cfg(feature = "naga-onboard-profile-write-lab")]
                RequestBody::OnboardApplyPoll { connection, job } => {
                    dpi.poll_onboard_apply(connection, job, &inventory.reader)
                }
                #[cfg(any(
                    feature = "naga-polling-write-lab",
                    feature = "viper-polling-write-lab"
                ))]
                RequestBody::PollingApplyCapability { connection } => {
                    ResponseBody::PollingApplyCapability {
                        connection,
                        rates: (dpi_access.polling_applier.is_some()
                            && inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .is_ok_and(|target| target.is_mouse_polling_lab_connection()))
                        .then_some(razinux_core::ipc::PollingApplyDraft::LAB_RATES),
                    }
                }
                #[cfg(any(
                    feature = "naga-polling-write-lab",
                    feature = "viper-polling-write-lab"
                ))]
                RequestBody::PollingApplyStart { connection, draft } => dpi.start_polling_apply(
                    connection,
                    draft,
                    &inventory.reader,
                    dpi_access.polling_applier.as_ref(),
                ),
                #[cfg(any(
                    feature = "naga-polling-write-lab",
                    feature = "viper-polling-write-lab"
                ))]
                RequestBody::PollingApplyPoll { connection, job } => {
                    dpi.poll_polling_apply(connection, job, &inventory.reader)
                }
                #[cfg(feature = "naga-side-button-editor")]
                RequestBody::SideButtonApplyCapability { connection } => {
                    ResponseBody::SideButtonApplyCapability {
                        connection,
                        scope: if dpi_access.side_button_applier.is_some() {
                            inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .map(|target| {
                                    razinux_core::ipc::SideButtonApplyScope::for_connection(&target)
                                })
                                .unwrap_or_default()
                        } else {
                            razinux_core::ipc::SideButtonApplyScope::ReadOnly
                        },
                    }
                }
                #[cfg(feature = "naga-side-button-editor")]
                RequestBody::SideButtonApplyStart { connection, draft } => dpi
                    .start_side_button_apply(
                        connection,
                        draft,
                        &inventory.reader,
                        dpi_access.side_button_applier.as_ref(),
                    ),
                #[cfg(feature = "naga-side-button-editor")]
                RequestBody::SideButtonApplyPoll { connection, job } => {
                    dpi.poll_side_button_apply(connection, job, &inventory.reader)
                }
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                RequestBody::KeyboardSlotCapability { connection } => {
                    ResponseBody::KeyboardSlotCapability {
                        connection,
                        enabled: dpi_access.keyboard_slots.is_some()
                            && inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .is_ok_and(|target| target.is_keyboard_slot_lab_connection()),
                    }
                }
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                RequestBody::KeyboardSlotStart {
                    connection,
                    request,
                } => dpi.start_keyboard_slot(
                    connection,
                    *request,
                    &inventory.reader,
                    dpi_access.keyboard_slots.as_ref(),
                ),
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                RequestBody::KeyboardSlotPoll { connection, job } => {
                    dpi.poll_keyboard_slot(connection, job, &inventory.reader)
                }
                #[cfg(feature = "naga-power-write-lab")]
                RequestBody::PowerApplyCapability { connection } => {
                    ResponseBody::PowerApplyCapability {
                        connection,
                        enabled: dpi_access.power_applier.is_some()
                            && inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .is_ok_and(|target| target.is_naga_power_lab_connection()),
                    }
                }
                #[cfg(feature = "naga-power-write-lab")]
                RequestBody::PowerApplyStart { connection, draft } => dpi.start_power_apply(
                    connection,
                    draft,
                    &inventory.reader,
                    dpi_access.power_applier.as_ref(),
                ),
                #[cfg(feature = "naga-power-write-lab")]
                RequestBody::PowerApplyPoll { connection, job } => {
                    dpi.poll_power_apply(connection, job, &inventory.reader)
                }
                #[cfg(feature = "naga-lighting-editor")]
                RequestBody::LightingApplyCapability { connection } => {
                    ResponseBody::LightingApplyCapability {
                        connection,
                        enabled: dpi_access.lighting_applier.is_some()
                            && inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .is_ok_and(|target| target.lighting_apply_target().is_some()),
                    }
                }
                #[cfg(feature = "naga-lighting-editor")]
                RequestBody::LightingApplyStart { connection, draft } => dpi.start_lighting_apply(
                    connection,
                    draft,
                    &inventory.reader,
                    dpi_access.lighting_applier.as_ref(),
                ),
                #[cfg(feature = "naga-lighting-editor")]
                RequestBody::LightingApplyPoll { connection, job } => {
                    dpi.poll_lighting_apply(connection, job, &inventory.reader)
                }
                #[cfg(feature = "naga-lighting-editor")]
                RequestBody::LightingPreviewCapability { connection } => {
                    ResponseBody::LightingPreviewCapability {
                        connection,
                        enabled: dpi_access.lighting_previewer.is_some()
                            && inventory
                                .reader
                                .freeze()
                                .resolve_connection(connection)
                                .is_ok_and(|target| target.is_naga_lighting_lab_connection()),
                    }
                }
                #[cfg(feature = "naga-lighting-editor")]
                RequestBody::LightingPreviewStart { connection, effect } => dpi
                    .start_lighting_preview(
                        connection,
                        effect,
                        &inventory.reader,
                        dpi_access.lighting_previewer.as_ref(),
                    ),
                #[cfg(feature = "naga-lighting-editor")]
                RequestBody::LightingPreviewPoll { connection, job } => {
                    dpi.poll_lighting_preview(connection, job, &inventory.reader)
                }
                #[cfg(feature = "naga-lighting-editor")]
                RequestBody::LightingPreviewStop { connection, job } => {
                    dpi.stop_lighting_preview(connection, job, &inventory.reader)
                }
                RequestBody::Ping => ResponseBody::Pong { instance },
                RequestBody::Status => ResponseBody::Status(SessionStatus {
                    instance,
                    uptime_ms: started.elapsed().as_millis().min(u64::MAX as u128) as u64,
                    active_connections: stop.active_connections() as u16,
                    workspace_ready,
                    workspace_directory: workspace_directory.clone(),
                    device_control_ready: false,
                    inventory: inventory.reader.freeze().status,
                }),
                RequestBody::Shutdown => ResponseBody::ShutdownAccepted,
                RequestBody::ShutdownIdle {
                    instance: expected,
                    workspace,
                } => {
                    if expected != instance || workspace_directory.as_ref() != Some(&workspace) {
                        super::workspace::error(
                            ErrorCode::Conflict,
                            "The resident or workspace changed before restart",
                        )
                    } else if !maintenance_peer {
                        super::workspace::error(
                            ErrorCode::Busy,
                            "Restart requires a fresh maintenance connection",
                        )
                    } else if equalizer.active() {
                        super::workspace::error(
                            ErrorCode::Busy,
                            "Stop the equaliser route before restarting the resident",
                        )
                    } else {
                        match stop.shutdown_idle(|| !equalizer.active()) {
                            Ok(true) => ResponseBody::ShutdownAccepted,
                            Ok(false) => super::workspace::error(
                                ErrorCode::Busy,
                                "Another application is using the resident service",
                            ),
                            Err(error) => {
                                super::workspace::error(ErrorCode::Unavailable, error.to_string())
                            }
                        }
                    }
                }
                operation @ (RequestBody::RecordingSources {}
                | RequestBody::RecordingSource { .. }
                | RequestBody::RecordingStart { .. }
                | RequestBody::RecordingStop { .. }
                | RequestBody::RecordingPoll { .. }
                | RequestBody::RecordingChunk { .. }
                | RequestBody::RecordingCancel { .. }) => {
                    recording.handle(operation, &stop.stopped)
                }
                operation @ (RequestBody::InventoryBeginRead {}
                | RequestBody::InventoryRead { .. }
                | RequestBody::InventoryRefresh {}) => inventory_reads.handle(operation, now),
                operation => transfers.handle(operation, now),
            }
        };
        // Ordinary workspace work gets its normal post-processing write
        // budget. A live recording retains its original bound through the
        // first Completed write; only success advances to the next request.
        let until = recording.frame_deadline(Instant::now() + FRAME_TIMEOUT);
        let until = recording_until.map_or(until, |active| until.min(active));
        let result = write_message(
            &mut Deadline::until(&mut stream, until),
            &Response {
                version: VERSION,
                request_id: request.request_id,
                body,
            },
        );
        if shutdown {
            let _ = stop.stop();
            return;
        }
        if result.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recording::{Driver, Provider, Read, Source};
    use nix::sys::socket::{MsgFlags, send, setsockopt, sockopt};
    use razinux_core::recording::{RecordingPhase, StopTrigger};
    use std::{io::Read as _, os::fd::AsRawFd, time::Duration};

    struct ImmediateCapture {
        admitted: bool,
        retired: Arc<AtomicBool>,
    }
    impl Drop for ImmediateCapture {
        fn drop(&mut self) {
            self.retired.store(true, Ordering::Release);
        }
    }
    impl Driver for ImmediateCapture {
        fn poll(&mut self, _: Instant, _: &AtomicBool) -> io::Result<Read> {
            Ok(if self.admitted {
                Read::Pending {
                    partial_frame: false,
                }
            } else {
                self.admitted = true;
                Read::Started { at_us: 100 }
            })
        }
        fn clock_us(&mut self, _: &AtomicBool) -> io::Result<u64> {
            Ok(200)
        }
    }
    struct ImmediateSource(Arc<AtomicBool>);
    impl Source for ImmediateSource {
        fn path(&self) -> &[u8] {
            b"/dev/authored-publication-test"
        }
        fn name(&self) -> Option<&[u8]> {
            None
        }
        fn open(self: Box<Self>, _: &AtomicBool) -> io::Result<Box<dyn Driver>> {
            Ok(Box::new(ImmediateCapture {
                admitted: false,
                retired: self.0,
            }))
        }
    }
    struct ImmediateProvider(Arc<AtomicBool>);
    impl Provider for ImmediateProvider {
        fn sources(&self, _: &AtomicBool) -> io::Result<Vec<Box<dyn Source>>> {
            Ok(vec![Box::new(ImmediateSource(self.0.clone()))])
        }
    }
    fn exchange(peer: &mut UnixStream, body: RequestBody) -> ResponseBody {
        write_message(
            peer,
            &Request {
                version: VERSION,
                request_id: 1,
                body,
            },
        )
        .unwrap();
        read_message::<Response>(peer).unwrap().unwrap().body
    }
    struct StoppingPeer {
        peer: UnixStream,
        outbound: UnixStream,
        worker: JoinHandle<()>,
        retired: Arc<AtomicBool>,
        recording: ProfileId,
    }
    fn stopping_peer() -> StoppingPeer {
        let (mut peer, stream) = UnixStream::pair().unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        setsockopt(&stream, sockopt::SndBuf, &512).unwrap();
        let outbound = stream.try_clone().unwrap();
        let (wake, _wake_peer) = UnixStream::pair().unwrap();
        let stopped = Arc::new(AtomicBool::new(false));
        let stop = Shutdown {
            stopped,
            wake: Arc::new(wake),
            active: Arc::new(AtomicUsize::new(1)),
            admission: Arc::new(Mutex::new(())),
        };
        let retired = Arc::new(AtomicBool::new(false));
        let access =
            super::super::recording::Access::new(Arc::new(ImmediateProvider(retired.clone())));
        let worker = thread::spawn(move || {
            serve(
                stream,
                stop,
                ProfileId::new_v4(),
                Instant::now(),
                None,
                super::super::inventory::Access::new(crate::inventory::Reader::disabled()),
                super::super::audio_inventory::Access::default(),
                super::super::equalizer::Access::default(),
                None,
                access,
                super::super::playback::Access::default(),
                super::super::dpi::Access::default(),
            );
        });
        let ResponseBody::RecordingSources { catalogue, .. } =
            exchange(&mut peer, RequestBody::RecordingSources {})
        else {
            panic!("missing source catalogue")
        };
        let ResponseBody::RecordingSource { source, .. } = exchange(
            &mut peer,
            RequestBody::RecordingSource {
                catalogue,
                offset: 0,
            },
        ) else {
            panic!("missing selected source")
        };
        let ResponseBody::RecordingStarted { recording } = exchange(
            &mut peer,
            RequestBody::RecordingStart {
                source: source.id,
                consent: true,
                stop: StopTrigger::External {},
            },
        ) else {
            panic!("missing recording")
        };
        assert!(matches!(
            exchange(&mut peer, RequestBody::RecordingPoll { recording }),
            ResponseBody::RecordingStatus(status) if status.phase == RecordingPhase::Recording
        ));
        assert!(matches!(
            exchange(&mut peer, RequestBody::RecordingStop { recording }),
            ResponseBody::RecordingStatus(status) if status.phase == RecordingPhase::Stopping
        ));
        StoppingPeer {
            peer,
            outbound,
            worker,
            retired,
            recording,
        }
    }
    #[test]
    fn first_completed_write_keeps_the_original_stop_budget_under_backpressure() {
        let StoppingPeer {
            mut peer,
            outbound,
            worker,
            retired,
            recording,
        } = stopping_peer();
        thread::sleep(Duration::from_millis(950));
        // Fill only the owned socket's outbound queue, while serve waits for a
        // request. No fabricated input or slow driver retirement is involved.
        let mut filler_len = 0;
        loop {
            match send(outbound.as_raw_fd(), &[0; 4096], MsgFlags::MSG_DONTWAIT) {
                Ok(count) => filler_len += count,
                Err(nix::errno::Errno::EAGAIN) => break,
                Err(error) => panic!("cannot fill owned socket: {error}"),
            }
        }
        drop(outbound);
        write_message(
            &mut peer,
            &Request {
                version: VERSION,
                request_id: 2,
                body: RequestBody::RecordingPoll { recording },
            },
        )
        .unwrap();
        let retirement_until = Instant::now() + Duration::from_millis(250);
        while !retired.load(Ordering::Acquire) && Instant::now() < retirement_until {
            thread::sleep(Duration::from_millis(1));
        }
        let finished_before_backpressure = retired.load(Ordering::Acquire);
        // Past the original Stop budget, inside a renewed write budget.
        thread::sleep(Duration::from_millis(1_200));
        let retired_peer_before_drain = worker.is_finished();
        peer.read_exact(&mut vec![0; filler_len]).unwrap();
        let published = read_message::<Response>(&mut peer).unwrap();
        drop(peer);
        worker.join().unwrap();
        assert!(
            finished_before_backpressure,
            "capture finalisation was not immediate"
        );
        assert!(
            published.is_none(),
            "Completed was published after the original Stop deadline: {published:?}"
        );
        assert!(
            retired_peer_before_drain,
            "peer retained a renewed write budget after Stop expired"
        );
    }
    #[test]
    fn successful_completed_publication_releases_stop_budget_for_later_reads() {
        let StoppingPeer {
            mut peer,
            outbound,
            worker,
            retired,
            recording,
        } = stopping_peer();
        drop(outbound);
        let completed = exchange(&mut peer, RequestBody::RecordingPoll { recording });
        assert!(
            matches!(&completed, ResponseBody::RecordingStatus(status) if status.phase == RecordingPhase::Completed && status.steps == 0)
        );
        assert!(retired.load(Ordering::Acquire));
        // Keep ordinary frame reads alive beyond the old two-second Stop
        // deadline. Completed data retains its independent fifteen-second life.
        for _ in 0..5 {
            thread::sleep(Duration::from_millis(450));
            assert!(matches!(
                exchange(&mut peer, RequestBody::Ping),
                ResponseBody::Pong { .. }
            ));
        }
        assert_eq!(
            exchange(&mut peer, RequestBody::RecordingPoll { recording }),
            completed
        );
        assert_eq!(
            exchange(&mut peer, RequestBody::RecordingStop { recording }),
            completed
        );
        assert!(matches!(
            exchange(&mut peer, RequestBody::RecordingChunk { recording, offset: 0 }),
            ResponseBody::RecordingChunk { recording: id, offset: 0, total: 2, bytes } if id == recording && bytes == b"[]"
        ));
        drop(peer);
        worker.join().unwrap();
    }
    #[test]
    fn ordinary_workspace_work_keeps_its_post_processing_response_budget() {
        let root =
            std::env::temp_dir().join(format!("rz-workspace-budget-{}", ProfileId::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("workspace.sqlite3");
        let repository = crate::workspace_repository::Repository::open(&path).unwrap();
        let store = Arc::new(super::super::workspace::Store::new(repository));
        let locked = rusqlite::Connection::open(&path).unwrap();
        locked.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let (mut peer, stream) = UnixStream::pair().unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let (wake, _wake_peer) = UnixStream::pair().unwrap();
        let stop = Shutdown {
            stopped: Arc::new(AtomicBool::new(false)),
            wake: Arc::new(wake),
            active: Arc::new(AtomicUsize::new(1)),
            admission: Arc::new(Mutex::new(())),
        };
        let worker = thread::spawn(move || {
            serve(
                stream,
                stop,
                ProfileId::new_v4(),
                Instant::now(),
                Some(store),
                super::super::inventory::Access::new(crate::inventory::Reader::disabled()),
                super::super::audio_inventory::Access::default(),
                super::super::equalizer::Access::default(),
                None,
                super::super::recording::Access::default(),
                super::super::playback::Access::default(),
                super::super::dpi::Access::default(),
            )
        });
        // The real repository's two-second busy timeout consumes the earlier
        // socket-read budget. Its storage failure must still be publishable;
        // there is no capture whose absolute operation deadline could expire.
        let started = Instant::now();
        write_message(
            &mut peer,
            &Request {
                version: VERSION,
                request_id: 1,
                body: RequestBody::WorkspaceBeginRead,
            },
        )
        .unwrap();
        let response = read_message::<Response>(&mut peer);
        let elapsed = started.elapsed();
        let usable = if matches!(
            &response,
            Ok(Some(Response {
                body: ResponseBody::Error {
                    code: ErrorCode::Storage,
                    ..
                },
                ..
            }))
        ) {
            Some(exchange(&mut peer, RequestBody::Ping))
        } else {
            None
        };
        drop(peer);
        worker.join().unwrap();
        locked.execute_batch("ROLLBACK").unwrap();
        drop(locked);
        std::fs::remove_dir_all(root).unwrap();
        assert!(
            elapsed >= FRAME_TIMEOUT,
            "fixture did not consume the read budget: {elapsed:?}"
        );
        assert!(
            matches!(
                response,
                Ok(Some(Response {
                    body: ResponseBody::Error {
                        code: ErrorCode::Storage,
                        ..
                    },
                    ..
                }))
            ),
            "ordinary workspace response lost after {elapsed:?}: {response:?}"
        );
        assert!(matches!(usable, Some(ResponseBody::Pong { .. })));
    }
    #[test]
    fn shutdown_joins_every_owned_worker_even_when_one_panics() {
        let finished = Arc::new(AtomicBool::new(false));
        let observed = finished.clone();
        let failed = thread::spawn(|| panic!("deliberate test worker failure"));
        let delayed = thread::spawn(move || {
            thread::sleep(std::time::Duration::from_millis(25));
            observed.store(true, Ordering::Release);
        });
        assert!(join_workers(vec![failed, delayed]).is_err());
        assert!(finished.load(Ordering::Acquire));
    }
}
