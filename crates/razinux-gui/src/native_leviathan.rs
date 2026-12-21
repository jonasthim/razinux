//! Explicit saved-profile playback control. All device selection and routing use
//! the resident's observed USB parent generation and PipeWire graph identity.
use crate::{
    atomic_files,
    file_picker::{Picker, Selection},
    native_read::ConnectionRead,
    workspace_connection::ServiceConfig,
};
use eframe::egui::Context;
use razinux_audio::{
    LEVIATHAN_REFERENCE_SOURCE_LIMIT, LeviathanEqConfig, import_leviathan_reference,
};
use razinux_core::{
    audio_inventory::{PlaybackObservation, UsbPlaybackDevice},
    inventory::UsbParent,
    ipc::{
        EqualizerRoutePhase, EqualizerRouteStatus, LeviathanStereoRouteRequest,
        PlaybackEqualizerSettings, PlaybackRouteKind,
    },
    workspace::LeviathanStereoIntent,
};
use std::{
    fs::File,
    io::{self, Read},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const REFRESH: Duration = Duration::from_secs(2);
const MAX_AGE: Duration = Duration::from_secs(5);
const REPAINT: Duration = Duration::from_millis(100);
const REFERENCE_FILE: &str = "leviathan-speaker-reference.json";
const REFERENCE_JSON_LIMIT: usize = 162_000;

fn reference_path(config: &ServiceConfig) -> PathBuf {
    config.state.join(REFERENCE_FILE)
}

fn read_regular(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    use rustix::fs::{Mode, OFlags};
    let fd = rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let file = File::from(fd);
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("Choose a regular speaker reference file"));
    }
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::other("Speaker reference exceeds the size limit"));
    }
    Ok(bytes)
}

fn reference_available(path: &Path) -> Result<bool, String> {
    match read_regular(path, REFERENCE_JSON_LIMIT) {
        Ok(data) => LeviathanEqConfig::from_reference_json(&data)
            .map(|_| true)
            .map_err(|error| error.to_string()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

fn import_file(source: &Path, destination: &Path) -> Result<(), String> {
    let source = read_regular(source, LEVIATHAN_REFERENCE_SOURCE_LIMIT)
        .map_err(|error| error.to_string())?;
    let reference = import_leviathan_reference(&source).map_err(|error| error.to_string())?;
    // The destination is exclusively Razinux's local reference file. The user
    // explicitly requested import; an invalid source never replaces it.
    atomic_files::write(destination, &reference, true)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Target {
    pub parent: UsbParent,
    pub cookie: u32,
    pub serial: u64,
}

impl Target {
    fn matching(observed: &PlaybackObservation, product_id: u16) -> Vec<(Self, String)> {
        observed
            .sinks
            .iter()
            .filter_map(|sink| {
                let parent = &sink.usb.as_ref()?.parent;
                if parent.product_id != product_id
                    || !observed.contains_usb_leviathan_target(
                        parent,
                        observed.graph_cookie,
                        sink.serial,
                    )
                {
                    return None;
                }
                Some((
                    Self {
                        parent: parent.clone(),
                        cookie: observed.graph_cookie,
                        serial: sink.serial,
                    },
                    format!(
                        "{} ({})",
                        sink.node_name,
                        String::from_utf8_lossy(&parent.generation.sysfs_path)
                    ),
                ))
            })
            .collect()
    }

    fn request(
        &self,
        intent: LeviathanStereoIntent,
        reference: &Path,
    ) -> Option<LeviathanStereoRouteRequest> {
        if intent.product_id != self.parent.product_id {
            return None;
        }
        Some(LeviathanStereoRouteRequest {
            graph_cookie: self.cookie,
            target_serial: self.serial,
            dialogue_level: intent.dialogue_level,
            equalizer: Some(PlaybackEqualizerSettings {
                reference: reference.as_os_str().as_bytes().to_vec(),
                gains: intent.gains,
            }),
        })
    }

    fn route_matches(&self, status: &EqualizerRouteStatus) -> bool {
        status.graph_cookie == self.cookie
            && status.target_serial == self.serial
            && matches!(
                status.processor,
                PlaybackRouteKind::LeviathanStereo | PlaybackRouteKind::LeviathanStereoEqualizer
            )
    }
}

struct Snapshot {
    observed: Result<PlaybackObservation, String>,
    reference: Result<bool, String>,
    route: Result<Option<EqualizerRouteStatus>, String>,
}

#[derive(Default)]
pub(crate) struct Control {
    read: ConnectionRead<Snapshot, ()>,
    action: ConnectionRead<EqualizerRouteStatus, ()>,
    snapshot: Option<(Instant, Result<Snapshot, String>)>,
    picker: Option<(Picker, PathBuf)>,
    importer: Option<atomic_files::Job>,
    pub selected: Option<Target>,
    gear_parent: Option<UsbParent>,
    pub message: Option<Result<String, String>>,
}

impl Control {
    pub fn poll(&mut self, ctx: &Context) {
        self.read.poll(Some(()));
        if let Some(result) = self.read.take_result(()) {
            self.snapshot = Some((Instant::now(), result));
        }
        self.action.poll(Some(()));
        if let Some(result) = self.action.take_result(()) {
            self.message = Some(result.and_then(|status| match status.phase {
                EqualizerRoutePhase::Starting => Ok("Playback route requested".into()),
                EqualizerRoutePhase::Stopping => Ok("Stopping playback processing".into()),
                EqualizerRoutePhase::Stopped => Ok("Playback processing stopped".into()),
                EqualizerRoutePhase::Failed { message } => Err(message),
                EqualizerRoutePhase::FilterLoaded => Ok("Playback filter loaded".into()),
            }));
            // Any observation overlapping the request is stale.
            self.read.clear();
            self.snapshot = None;
        }
        if let Some(result) = self.picker.as_ref().and_then(|(picker, _)| picker.poll()) {
            let (_, destination) = self.picker.take().expect("picker returned a result");
            match result {
                Ok(Some(source)) => {
                    match atomic_files::Job::spawn(move || import_file(&source, &destination)) {
                        Ok(job) => self.importer = Some(job),
                        Err(error) => self.message = Some(Err(error)),
                    }
                }
                Ok(None) => {}
                Err(error) => self.message = Some(Err(error)),
            }
        }
        if let Some(result) = self.importer.as_ref().and_then(atomic_files::Job::poll) {
            self.importer = None;
            self.message = Some(result.map(|()| "Verified speaker reference imported".into()));
            self.read.clear();
            self.snapshot = None;
        }
        if self.read.pending() || self.busy() {
            ctx.request_repaint_after(REPAINT);
        }
    }

    pub fn refresh(&mut self, config: &ServiceConfig, ctx: &Context) {
        let due = self
            .snapshot
            .as_ref()
            .is_none_or(|(at, _)| at.elapsed() >= REFRESH);
        if !self.busy() && !self.read.pending() && due {
            let path = reference_path(config);
            let route_config = config.clone();
            self.read
                .start_with((), config, "speaker-playback", move |client, cancelled| {
                    let observed = client
                        .observe_audio_playback()
                        .map_err(|error| error.to_string());
                    // A failed observation invalidates the session. Reconnect for the
                    // independent resident route status instead of reporting a stale error.
                    let route = if observed.is_ok() {
                        client
                            .observe_equalizer()
                            .map_err(|error| error.to_string())
                    } else {
                        route_config
                            .connect_existing_cancellable(cancelled)
                            .and_then(|mut client| {
                                client
                                    .observe_equalizer()
                                    .map_err(|error| error.to_string())
                            })
                    };
                    Ok(Snapshot {
                        observed,
                        route,
                        reference: reference_available(&path),
                    })
                });
        }
        ctx.request_repaint_after(if self.read.pending() || self.busy() {
            REPAINT
        } else {
            REFRESH
        });
    }

    fn current(&self) -> Option<&Snapshot> {
        let (at, result) = self.snapshot.as_ref()?;
        (at.elapsed() < MAX_AGE)
            .then(|| result.as_ref().ok())
            .flatten()
    }

    pub fn observation_error(&self) -> Option<&str> {
        match &self.snapshot.as_ref()?.1 {
            Ok(snapshot) => snapshot.observed.as_ref().err().map(String::as_str),
            Err(error) => Some(error.as_str()),
        }
    }

    pub fn gear_devices(&self) -> Vec<UsbPlaybackDevice> {
        self.current()
            .and_then(|snapshot| snapshot.observed.as_ref().ok())
            .map(PlaybackObservation::razer_usb_devices)
            .unwrap_or_default()
    }

    pub fn refresh_gear(&mut self) {
        self.read.clear();
        self.snapshot = None;
    }

    pub fn restrict_to_gear_parent(&mut self, parent: UsbParent) {
        self.gear_parent = Some(parent);
        self.selected = None;
    }

    pub fn clear_gear_parent(&mut self) {
        if self.gear_parent.take().is_some() {
            self.selected = None;
        }
    }

    pub fn gear_parent_selected(&self) -> bool {
        self.gear_parent.is_some()
    }

    pub fn gear_connection(&self) -> Option<bool> {
        let parent = self.gear_parent.as_ref()?;
        Some(
            self.current()
                .and_then(|snapshot| snapshot.observed.as_ref().ok())
                .is_some_and(|observed| {
                    observed.sinks.iter().any(|sink| {
                        sink.usb
                            .as_ref()
                            .is_some_and(|usb| usb.parent.same_connection(parent))
                    })
                }),
        )
    }

    pub fn targets(&mut self, product_id: u16) -> Vec<(Target, String)> {
        let Some(snapshot) = self.current() else {
            return Vec::new();
        };
        let Ok(observed) = &snapshot.observed else {
            return Vec::new();
        };
        let mut choices = Target::matching(observed, product_id);
        if let Some(parent) = &self.gear_parent {
            choices.retain(|(target, _)| target.parent.same_connection(parent));
        }
        if !choices
            .iter()
            .any(|(target, _)| Some(target) == self.selected.as_ref())
        {
            self.selected = (choices.len() == 1).then(|| choices[0].0.clone());
        }
        choices
    }

    pub fn reference(&self) -> Option<Result<bool, &str>> {
        Some(
            self.current()?
                .reference
                .as_ref()
                .copied()
                .map_err(String::as_str),
        )
    }

    pub fn route(&self) -> Option<&EqualizerRouteStatus> {
        self.current()?.route.as_ref().ok()?.as_ref()
    }

    pub fn route_error(&self) -> Option<&str> {
        self.current()?.route.as_ref().err().map(String::as_str)
    }

    pub fn activity(&self) -> Option<&'static str> {
        if self.importer.is_some() {
            Some("Importing and verifying the speaker reference…")
        } else if self.picker.is_some() {
            Some("Choose a speaker reference file")
        } else if self.action.pending() {
            Some("Waiting for playback service…")
        } else {
            None
        }
    }

    pub fn busy(&self) -> bool {
        self.action.pending() || self.picker.is_some() || self.importer.is_some()
    }

    pub fn selected_route(&self) -> Option<&EqualizerRouteStatus> {
        let route = self.route()?;
        self.selected
            .as_ref()?
            .route_matches(route)
            .then_some(route)
    }

    pub fn route_active(&self) -> bool {
        self.route().is_some_and(|route| {
            matches!(
                route.phase,
                EqualizerRoutePhase::Starting
                    | EqualizerRoutePhase::FilterLoaded
                    | EqualizerRoutePhase::Stopping
            )
        })
    }

    pub fn can_stop(&self) -> bool {
        !self.busy()
            && self
                .selected
                .as_ref()
                .zip(self.route())
                .is_some_and(|(target, route)| {
                    target.route_matches(route)
                        && matches!(
                            route.phase,
                            EqualizerRoutePhase::Starting | EqualizerRoutePhase::FilterLoaded
                        )
                })
    }

    pub fn can_apply(&self, intent: LeviathanStereoIntent) -> bool {
        !self.busy()
            && !self.read.pending()
            && !self.route_active()
            && self.reference() == Some(Ok(true))
            && self
                .selected
                .as_ref()
                .zip(self.current())
                .is_some_and(|(target, snapshot)| {
                    target.parent.product_id == intent.product_id
                        && self
                            .gear_parent
                            .as_ref()
                            .is_none_or(|parent| target.parent.same_connection(parent))
                        && snapshot.route.is_ok()
                        && snapshot.observed.as_ref().is_ok_and(|observed| {
                            observed.contains_usb_leviathan_target(
                                &target.parent,
                                target.cookie,
                                target.serial,
                            )
                        })
                })
    }

    pub fn browse(&mut self, config: &ServiceConfig) {
        if self.busy() {
            return;
        }
        self.message = None;
        match Picker::start(Selection::OpenLeviathanReference) {
            Ok(picker) => self.picker = Some((picker, reference_path(config))),
            Err(error) => self.message = Some(Err(error)),
        }
    }

    pub fn apply(&mut self, config: &ServiceConfig, intent: LeviathanStereoIntent) {
        if !self.can_apply(intent) {
            return;
        }
        let target = self.selected.clone().expect("validated selection");
        let Some(request) = target.request(intent, &reference_path(config)) else {
            return;
        };
        self.message = None;
        self.action
            .start_with((), config, "speaker-apply", move |client, _| {
                client
                    .start_usb_leviathan_stereo(target.parent, request, true)
                    .map_err(|error| error.to_string())
            });
    }

    pub fn stop(&mut self, config: &ServiceConfig) {
        if !self.can_stop() {
            return;
        }
        let job = self.route().expect("validated route").job;
        self.message = None;
        self.action
            .start_with((), config, "speaker-stop", move |client, _| {
                client
                    .stop_equalizer(job)
                    .map_err(|error| error.to_string())
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::{
        ProfileId,
        audio_inventory::{PlaybackSink, UsbPlaybackParent},
        inventory::UsbGeneration,
        ipc::{EQUALIZER_BANDS, EqualizerGains},
    };

    // Software fixture using the observed Linux USB-parent/ALSA relationship.
    // Product IDs are from the pinned driver manifests; no speaker is opened.
    fn sink(serial: u64, product_id: u16, stereo: bool) -> PlaybackSink {
        PlaybackSink {
            serial,
            node_name: format!("fixture-sink-{serial}"),
            stereo,
            usb: Some(UsbPlaybackParent {
                alsa_card: serial as u32,
                pipewire_device_serial: serial + 100,
                parent: UsbParent {
                    generation: UsbGeneration {
                        sysfs_path: format!("/sys/devices/testing/usb6/6-{serial}").into_bytes(),
                        device: 23,
                        inode: serial,
                        changed: 100,
                        changed_ns: 7,
                    },
                    vendor_id: 0x1532,
                    product_id,
                    product: Some("Fixture speaker".into()),
                },
            }),
        }
    }

    fn intent() -> LeviathanStereoIntent {
        LeviathanStereoIntent {
            product_id: 0x0532,
            gains: EqualizerGains::try_from([0.0; EQUALIZER_BANDS]).unwrap(),
            dialogue_level: Some(25),
        }
    }

    #[test]
    fn requires_a_current_matching_usb_generation_and_verified_reference() {
        let observed = PlaybackObservation {
            graph_cookie: 8,
            sinks: vec![
                sink(25, 0x0532, true),
                sink(26, 0x0532, true),
                sink(27, 0x0532, false),
                sink(28, 0x05a3, true),
                sink(29, 0xffff, true),
            ],
        };
        let mut control = Control {
            snapshot: Some((
                Instant::now(),
                Ok(Snapshot {
                    observed: Ok(observed),
                    reference: Ok(true),
                    route: Ok(None),
                }),
            )),
            ..Default::default()
        };
        let targets = control.targets(0x0532);
        assert_eq!(targets.len(), 2);
        assert!(control.selected.is_none());
        assert!(!control.can_apply(intent()));
        control.selected = Some(targets[0].0.clone());
        assert!(control.can_apply(intent()));
        let selected = control.selected.clone().unwrap();
        let request = selected
            .request(intent(), Path::new("/tmp/verified.json"))
            .unwrap();
        assert_eq!(
            (
                request.graph_cookie,
                request.target_serial,
                request.dialogue_level
            ),
            (8, 25, Some(25))
        );
        assert_eq!(request.equalizer.unwrap().gains, intent().gains);
        let (_, snapshot) = control.snapshot.as_mut().unwrap();
        let snapshot = snapshot.as_mut().unwrap();
        snapshot.reference = Ok(false);
        assert!(!control.can_apply(intent()));
        let (_, snapshot) = control.snapshot.as_mut().unwrap();
        let snapshot = snapshot.as_mut().unwrap();
        snapshot.reference = Ok(true);
        snapshot.observed.as_mut().unwrap().sinks[0]
            .usb
            .as_mut()
            .unwrap()
            .parent
            .generation
            .inode += 100;
        assert!(!control.can_apply(intent()));
        assert_eq!(control.targets(0x0532).len(), 2);
        assert!(control.selected.is_none());
        assert_eq!(control.targets(0x05a3).len(), 1);
        assert!(!control.can_apply(intent()));
        let (_, snapshot) = control.snapshot.as_mut().unwrap();
        let snapshot = snapshot.as_mut().unwrap();
        snapshot.observed = Err("No PipeWire graph".into());
        assert_eq!(control.reference(), Some(Ok(true)));
        assert_eq!(control.observation_error(), Some("No PipeWire graph"));
        assert!(control.targets(0x0532).is_empty());
        assert!(!control.can_apply(intent()));
        control.snapshot.as_mut().unwrap().0 = Instant::now() - MAX_AGE;
        assert!(!control.can_apply(intent()));
    }

    struct PrivateDirectory(PathBuf);
    impl PrivateDirectory {
        fn new() -> Self {
            use std::os::unix::fs::DirBuilderExt;
            let path = std::env::temp_dir().join(format!("rz-speaker-ui-{}", ProfileId::new_v4()));
            std::fs::DirBuilder::new()
                .mode(0o700)
                .create(&path)
                .unwrap();
            Self(path)
        }
    }
    impl Drop for PrivateDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    #[ignore = "requires a locally retained pinned official Leviathan driver installer"]
    fn desktop_applies_and_stops_the_saved_stereo_intent_through_the_resident() {
        use crate::{
            app::DesktopApp,
            ui::{state::Route, theme},
        };
        use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
        use razinux_core::{synapse4::Synapse4File, workspace::ImportConflict};
        use razinux_service::session::{Client, Server};
        use std::{
            sync::{atomic::Ordering, mpsc},
            thread,
        };

        let runtime = PrivateDirectory::new();
        let state = PrivateDirectory::new();
        let config = ServiceConfig {
            runtime: runtime.0.clone(),
            state: state.0.clone(),
            executable: PathBuf::from("/unused/razinux"),
            devices: false,
        };
        let source = PathBuf::from(
            std::env::var_os("RAZINUX_LEVIATHAN_UI_REFERENCE_SOURCE")
                .expect("pinned local installer"),
        );
        assert!(!reference_available(&reference_path(&config)).unwrap());
        import_file(&source, &reference_path(&config)).unwrap();
        assert!(reference_available(&reference_path(&config)).unwrap());
        let invalid = state.0.join("invalid.exe");
        std::fs::write(&invalid, b"invalid").unwrap();
        assert!(import_file(&invalid, &reference_path(&config)).is_err());
        assert!(reference_available(&reference_path(&config)).unwrap());
        let first = sink(25, 0x0532, true);
        let parent = first.usb.as_ref().unwrap().parent.clone();
        let observed = PlaybackObservation {
            graph_cookie: 8,
            sinks: vec![first, sink(28, 0x05a3, true)],
        };
        let (started, calls) = mpsc::channel();
        let server = Server::bind_state(&runtime.0, &state.0)
            .unwrap()
            .with_audio_playback_reader(move || Ok(observed.clone()))
            .with_leviathan_stereo_route(move |request, usb, cancelled, ready| {
                started.send((request, usb)).unwrap();
                ready();
                while !cancelled.load(Ordering::Acquire) {
                    thread::park_timeout(Duration::from_millis(10));
                }
                Ok(())
            });
        let shutdown = server.shutdown_handle();
        let server_thread = thread::spawn(move || server.run());
        let mut app = DesktopApp::demo();
        let mut bundle = Synapse4File::from_bytes(include_bytes!(
            "../../razinux/tests/fixtures/headset-stock-1330.synapse4"
        ))
        .unwrap()
        .draft_headset_profile(0)
        .unwrap();
        let (&device, headset) = bundle.profile.imported_headsets.first_key_value().unwrap();
        let mut edited = headset.clone();
        assert!(
            edited
                .playback_equalizer
                .as_mut()
                .unwrap()
                .select_preset(edited.model, "movie")
        );
        assert!(edited.set_center_focus(true));
        let intent = edited.leviathan_stereo_intent().unwrap();
        bundle.profile.imported_headsets.insert(device, edited);
        let profile = app
            .workspace
            .import_profile(bundle, ImportConflict::KeepBoth)
            .unwrap();
        app.configure_native_service(config.clone());
        app.navigate(Route::SavedHeadsetAudio(profile, device));
        let ctx = egui::Context::default();
        DesktopApp::configure(&ctx);
        ctx.enable_accesskit();
        let mut labels = std::collections::BTreeMap::new();
        let mut frame = |app: &mut DesktopApp, focus: Option<Id>| {
            if let Some(id) = focus {
                ctx.memory_mut(|memory| memory.request_focus(id));
            }
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        theme::WINDOW_SIZE.into(),
                    )),
                    events: focus
                        .map(|_| Event::Key {
                            key: Key::Enter,
                            physical_key: Some(Key::Enter),
                            pressed: true,
                            repeat: false,
                            modifiers: Modifiers::NONE,
                        })
                        .into_iter()
                        .collect(),
                    ..Default::default()
                },
                |ui| app.show(ui),
            );
            if let Some(update) = output.platform_output.accesskit_update.as_ref() {
                for (_, node) in &update.nodes {
                    if let Some(label) = node.label() {
                        labels.insert(label.to_owned(), node.is_disabled());
                    }
                }
            }
            output.textures_delta.clear();
            labels.clone()
        };
        for _ in 0..3 {
            frame(&mut app, None);
        }
        frame(
            &mut app,
            Some(
                Id::unique(("saved-headset-audio", profile, device))
                    .with("audio-page-selector")
                    .with(2usize),
            ),
        );
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            let labels = frame(&mut app, None);
            if labels.get("Apply to device") == Some(&false) {
                break;
            }
            assert!(
                Instant::now() < until,
                "playback controls did not become available: {labels:?}"
            );
            thread::sleep(Duration::from_millis(30));
        }
        assert!(
            calls.try_recv().is_err(),
            "rendering the page unexpectedly started playback"
        );
        frame(
            &mut app,
            Some(Id::unique("leviathan-live-playback").with("Apply to device")),
        );
        let (request, usb) = calls.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(usb, Some(parent));
        assert_eq!(request.graph_cookie, 8);
        assert_eq!(request.target_serial, 25);
        assert_eq!(request.dialogue_level, intent.dialogue_level);
        assert_eq!(
            request.equalizer.unwrap(),
            PlaybackEqualizerSettings {
                reference: reference_path(&config).as_os_str().as_bytes().to_vec(),
                gains: intent.gains
            }
        );
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            let labels = frame(&mut app, None);
            if labels.get("Stop processing") == Some(&false) {
                break;
            }
            assert!(
                Instant::now() < until,
                "stop control did not become available: {labels:?}"
            );
            thread::sleep(Duration::from_millis(30));
        }
        frame(
            &mut app,
            Some(Id::unique("leviathan-live-playback").with("Stop processing")),
        );
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            frame(&mut app, None);
            let status = Client::connect(&runtime.0)
                .unwrap()
                .observe_equalizer()
                .unwrap()
                .unwrap();
            if status.phase == EqualizerRoutePhase::Stopped {
                break;
            }
            assert!(Instant::now() < until, "route did not stop: {status:?}");
            thread::sleep(Duration::from_millis(30));
        }
        drop(app);
        shutdown.stop().unwrap();
        server_thread.join().unwrap().unwrap();
    }
}
