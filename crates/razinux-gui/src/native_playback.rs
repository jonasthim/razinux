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
    BLACKSHARK_REFERENCE_SOURCE_LIMIT, BlackSharkEqConfig, LEVIATHAN_REFERENCE_SOURCE_LIMIT,
    LeviathanEqConfig, import_blackshark_reference, import_leviathan_reference,
};
use razinux_core::{
    audio_inventory::{PlaybackObservation, UsbPlaybackDevice, supports_usb_playback_equalizer},
    inventory::UsbParent,
    ipc::{
        EqualizerRoutePhase, EqualizerRouteRequest, EqualizerRouteStatus,
        LeviathanStereoRouteRequest, PlaybackEqualizerSettings, PlaybackRouteKind,
    },
    workspace::{
        BlackSharkEqualizerIntent, ImportedHeadsetProfile, LeviathanStereoIntent,
        SavedHeadsetModel, WorkspaceError,
    },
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlaybackKind {
    BlackShark,
    Leviathan,
}

impl PlaybackKind {
    pub fn from_model(model: SavedHeadsetModel) -> Option<Self> {
        if model.blackshark_usb_product_id().is_some() {
            Some(Self::BlackShark)
        } else if model.leviathan_usb_product_id().is_some() {
            Some(Self::Leviathan)
        } else {
            None
        }
    }
    fn reference_path(self, config: &ServiceConfig) -> PathBuf {
        config.state.join(match self {
            Self::BlackShark => "blackshark-headphone-reference.json",
            Self::Leviathan => "leviathan-speaker-reference.json",
        })
    }
    fn source_limit(self) -> usize {
        match self {
            Self::BlackShark => BLACKSHARK_REFERENCE_SOURCE_LIMIT,
            Self::Leviathan => LEVIATHAN_REFERENCE_SOURCE_LIMIT,
        }
    }
    pub fn reference_label(self) -> &'static str {
        match self {
            Self::BlackShark => "Headphone reference",
            Self::Leviathan => "Speaker reference",
        }
    }
    pub fn import_label(self) -> &'static str {
        match self {
            Self::BlackShark => "Import headphone reference",
            Self::Leviathan => "Import speaker reference",
        }
    }
    fn import_message(self) -> &'static str {
        match self {
            Self::BlackShark => "Verified headphone reference imported",
            Self::Leviathan => "Verified speaker reference imported",
        }
    }
    pub fn choose_message(self) -> &'static str {
        match self {
            Self::BlackShark => {
                "Choose an official BlackShark V2 Pro driver installer or verified headphone configuration."
            }
            Self::Leviathan => {
                "Choose an official Leviathan V2 driver installer or verified speaker configuration."
            }
        }
    }
    fn from_parent(parent: &UsbParent) -> Self {
        if supports_usb_playback_equalizer(parent) {
            Self::BlackShark
        } else {
            Self::Leviathan
        }
    }
    fn contains_target(
        self,
        observed: &PlaybackObservation,
        parent: &UsbParent,
        serial: u64,
    ) -> bool {
        match self {
            Self::BlackShark => {
                observed.contains_usb_equalizer_target(parent, observed.graph_cookie, serial)
            }
            Self::Leviathan => {
                observed.contains_usb_leviathan_target(parent, observed.graph_cookie, serial)
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum PlaybackIntent {
    BlackShark(BlackSharkEqualizerIntent),
    Leviathan(LeviathanStereoIntent),
}
impl From<LeviathanStereoIntent> for PlaybackIntent {
    fn from(intent: LeviathanStereoIntent) -> Self {
        Self::Leviathan(intent)
    }
}
impl From<BlackSharkEqualizerIntent> for PlaybackIntent {
    fn from(intent: BlackSharkEqualizerIntent) -> Self {
        Self::BlackShark(intent)
    }
}
impl PlaybackIntent {
    pub fn from_profile(
        profile: &ImportedHeadsetProfile,
        kind: PlaybackKind,
    ) -> Result<Self, WorkspaceError> {
        match kind {
            PlaybackKind::BlackShark => profile.blackshark_equalizer_intent().map(Self::BlackShark),
            PlaybackKind::Leviathan => profile.leviathan_stereo_intent().map(Self::Leviathan),
        }
    }
    fn kind(self) -> PlaybackKind {
        match self {
            Self::BlackShark(_) => PlaybackKind::BlackShark,
            Self::Leviathan(_) => PlaybackKind::Leviathan,
        }
    }
    fn product_id(self) -> u16 {
        match self {
            Self::BlackShark(intent) => intent.product_id,
            Self::Leviathan(intent) => intent.product_id,
        }
    }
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
        return Err(io::Error::other("Choose a regular audio reference file"));
    }
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::other("Audio reference exceeds the size limit"));
    }
    Ok(bytes)
}

fn reference_available(path: &Path, kind: PlaybackKind) -> Result<bool, String> {
    match read_regular(path, 185_000) {
        Ok(data) => match kind {
            PlaybackKind::BlackShark => {
                BlackSharkEqConfig::from_reference_json(&data).map(|_| true)
            }
            PlaybackKind::Leviathan => LeviathanEqConfig::from_reference_json(&data).map(|_| true),
        }
        .map_err(|error| error.to_string()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

fn import_file(source: &Path, destination: &Path, kind: PlaybackKind) -> Result<(), String> {
    let source = read_regular(source, kind.source_limit()).map_err(|error| error.to_string())?;
    let reference = match kind {
        PlaybackKind::BlackShark => import_blackshark_reference(&source),
        PlaybackKind::Leviathan => import_leviathan_reference(&source),
    }
    .map_err(|error| error.to_string())?;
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
                    || !PlaybackKind::from_parent(parent).contains_target(
                        observed,
                        parent,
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
            && match PlaybackKind::from_parent(&self.parent) {
                PlaybackKind::BlackShark => {
                    status.processor == PlaybackRouteKind::BlackSharkEqualizer
                }
                PlaybackKind::Leviathan => matches!(
                    status.processor,
                    PlaybackRouteKind::LeviathanStereo
                        | PlaybackRouteKind::LeviathanStereoEqualizer
                ),
            }
    }
}

struct Snapshot {
    observed: Result<PlaybackObservation, String>,
    speaker_reference: Result<bool, String>,
    headphone_reference: Result<bool, String>,
    route: Result<Option<EqualizerRouteStatus>, String>,
}

#[derive(Default)]
pub(crate) struct Control {
    read: ConnectionRead<Snapshot, ()>,
    action: ConnectionRead<EqualizerRouteStatus, ()>,
    snapshot: Option<(Instant, Result<Snapshot, String>)>,
    picker: Option<(Picker, PathBuf, PlaybackKind)>,
    importer: Option<(atomic_files::Job, PlaybackKind)>,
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
        if let Some(result) = self
            .picker
            .as_ref()
            .and_then(|(picker, _, _)| picker.poll())
        {
            let (_, destination, kind) = self.picker.take().expect("picker returned a result");
            match result {
                Ok(Some(source)) => {
                    match atomic_files::Job::spawn(move || import_file(&source, &destination, kind))
                    {
                        Ok(job) => self.importer = Some((job, kind)),
                        Err(error) => self.message = Some(Err(error)),
                    }
                }
                Ok(None) => {}
                Err(error) => self.message = Some(Err(error)),
            }
        }
        if let Some(result) = self.importer.as_ref().and_then(|(job, _)| job.poll()) {
            let (_, kind) = self.importer.take().expect("import returned a result");
            self.message = Some(result.map(|()| kind.import_message().into()));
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
            let speaker_path = PlaybackKind::Leviathan.reference_path(config);
            let headphone_path = PlaybackKind::BlackShark.reference_path(config);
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
                        speaker_reference: reference_available(
                            &speaker_path,
                            PlaybackKind::Leviathan,
                        ),
                        headphone_reference: reference_available(
                            &headphone_path,
                            PlaybackKind::BlackShark,
                        ),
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

    pub fn reference(&self, kind: PlaybackKind) -> Option<Result<bool, &str>> {
        let snapshot = self.current()?;
        let result = match kind {
            PlaybackKind::BlackShark => &snapshot.headphone_reference,
            PlaybackKind::Leviathan => &snapshot.speaker_reference,
        };
        Some(result.as_ref().copied().map_err(String::as_str))
    }

    pub fn route(&self) -> Option<&EqualizerRouteStatus> {
        self.current()?.route.as_ref().ok()?.as_ref()
    }

    pub fn route_error(&self) -> Option<&str> {
        self.current()?.route.as_ref().err().map(String::as_str)
    }

    pub fn activity(&self) -> Option<&'static str> {
        if self.importer.is_some() {
            Some("Importing and verifying the audio reference…")
        } else if self.picker.is_some() {
            Some("Choose an audio reference file")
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

    pub fn can_apply(&self, intent: impl Into<PlaybackIntent>) -> bool {
        let intent = intent.into();
        !self.busy()
            && !self.read.pending()
            && !self.route_active()
            && self.reference(intent.kind()) == Some(Ok(true))
            && self
                .selected
                .as_ref()
                .zip(self.current())
                .is_some_and(|(target, snapshot)| {
                    target.parent.product_id == intent.product_id()
                        && self
                            .gear_parent
                            .as_ref()
                            .is_none_or(|parent| target.parent.same_connection(parent))
                        && snapshot.route.is_ok()
                        && snapshot.observed.as_ref().is_ok_and(|observed| {
                            observed.graph_cookie == target.cookie
                                && intent.kind().contains_target(
                                    observed,
                                    &target.parent,
                                    target.serial,
                                )
                        })
                })
    }

    pub fn browse(&mut self, config: &ServiceConfig, kind: PlaybackKind) {
        if self.busy() {
            return;
        }
        self.message = None;
        let selection = match kind {
            PlaybackKind::BlackShark => Selection::OpenBlackSharkReference,
            PlaybackKind::Leviathan => Selection::OpenLeviathanReference,
        };
        match Picker::start(selection) {
            Ok(picker) => self.picker = Some((picker, kind.reference_path(config), kind)),
            Err(error) => self.message = Some(Err(error)),
        }
    }

    pub fn apply(&mut self, config: &ServiceConfig, intent: PlaybackIntent) {
        if !self.can_apply(intent) {
            return;
        }
        let target = self.selected.clone().expect("validated selection");
        let reference = intent.kind().reference_path(config);
        self.message = None;
        self.action
            .start_with((), config, "playback-apply", move |client, _| {
                match intent {
                    PlaybackIntent::Leviathan(intent) => {
                        let request = target
                            .request(intent, &reference)
                            .ok_or("Playback device changed")?;
                        client.start_usb_leviathan_stereo(target.parent, request, true)
                    }
                    PlaybackIntent::BlackShark(intent) => {
                        let request = EqualizerRouteRequest {
                            graph_cookie: target.cookie,
                            target_serial: target.serial,
                            reference: reference.as_os_str().as_bytes().to_vec(),
                            gains: intent.gains,
                        };
                        client.start_usb_equalizer(target.parent, request, true)
                    }
                }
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
                    speaker_reference: Ok(true),
                    headphone_reference: Ok(false),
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
        snapshot.speaker_reference = Ok(false);
        assert!(!control.can_apply(intent()));
        let (_, snapshot) = control.snapshot.as_mut().unwrap();
        let snapshot = snapshot.as_mut().unwrap();
        snapshot.speaker_reference = Ok(true);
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
        assert_eq!(control.reference(PlaybackKind::Leviathan), Some(Ok(true)));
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
        desktop_trial(
            PlaybackKind::Leviathan,
            0x0532,
            include_bytes!("../../razinux/tests/fixtures/headset-stock-1330.synapse4"),
            "RAZINUX_LEVIATHAN_UI_REFERENCE_SOURCE",
        );
    }

    #[test]
    #[ignore = "requires the locally acquired pinned official BlackShark installers"]
    fn desktop_applies_and_stops_the_saved_blackshark_equalisers() {
        desktop_trial(
            PlaybackKind::BlackShark,
            0x0528,
            include_bytes!("../../razinux/tests/fixtures/headset-stock-1320.synapse4"),
            "RAZINUX_BLACKSHARK_2020_INSTALLER",
        );
        desktop_trial(
            PlaybackKind::BlackShark,
            0x0555,
            include_bytes!("../../razinux/tests/fixtures/headset-stock-1365.synapse4"),
            "RAZINUX_BLACKSHARK_2023_INSTALLER",
        );
    }

    fn desktop_trial(kind: PlaybackKind, product_id: u16, fixture: &[u8], source_var: &str) {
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
        let source = PathBuf::from(std::env::var_os(source_var).expect("pinned local installer"));
        assert!(!reference_available(&kind.reference_path(&config), kind).unwrap());
        import_file(&source, &kind.reference_path(&config), kind).unwrap();
        assert!(reference_available(&kind.reference_path(&config), kind).unwrap());
        let invalid = state.0.join("invalid.exe");
        std::fs::write(&invalid, b"invalid").unwrap();
        assert!(import_file(&invalid, &kind.reference_path(&config), kind).is_err());
        assert!(reference_available(&kind.reference_path(&config), kind).unwrap());
        let first = sink(25, product_id, true);
        let parent = first.usb.as_ref().unwrap().parent.clone();
        let observed = PlaybackObservation {
            graph_cookie: 8,
            sinks: vec![first, sink(28, 0x05a3, true)],
        };
        let (started, calls) = mpsc::channel();
        let speaker_started = started.clone();
        let server = Server::bind_state(&runtime.0, &state.0)
            .unwrap()
            .with_audio_playback_reader(move || Ok(observed.clone()))
            .with_leviathan_stereo_route(move |request, usb, cancelled, ready| {
                speaker_started
                    .send((
                        request.graph_cookie,
                        request.target_serial,
                        request.equalizer.unwrap(),
                        request.dialogue_level,
                        usb,
                    ))
                    .unwrap();
                ready();
                while !cancelled.load(Ordering::Acquire) {
                    thread::park_timeout(Duration::from_millis(10));
                }
                Ok(())
            })
            .with_equalizer_route(move |request, usb, cancelled, ready| {
                started
                    .send((
                        request.graph_cookie,
                        request.target_serial,
                        PlaybackEqualizerSettings {
                            reference: request.reference,
                            gains: request.gains,
                        },
                        None,
                        usb,
                    ))
                    .unwrap();
                ready();
                while !cancelled.load(Ordering::Acquire) {
                    thread::park_timeout(Duration::from_millis(10));
                }
                Ok(())
            });
        let shutdown = server.shutdown_handle();
        let server_thread = thread::spawn(move || server.run());
        let mut app = DesktopApp::demo();
        let mut bundle = Synapse4File::from_bytes(fixture)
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
        if kind == PlaybackKind::Leviathan {
            assert!(edited.set_center_focus(true));
        }
        let intent = PlaybackIntent::from_profile(&edited, kind).unwrap();
        let (gains, dialogue_level) = match intent {
            PlaybackIntent::Leviathan(value) => (value.gains, value.dialogue_level),
            PlaybackIntent::BlackShark(value) => (value.gains, None),
        };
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
            Some(Id::unique("live-playback-device").with("Apply to device")),
        );
        let (cookie, serial, settings, level, usb) =
            calls.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(usb, Some(parent));
        assert_eq!((cookie, serial, level), (8, 25, dialogue_level));
        assert_eq!(
            settings,
            PlaybackEqualizerSettings {
                reference: kind.reference_path(&config).as_os_str().as_bytes().to_vec(),
                gains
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
            Some(Id::unique("live-playback-device").with("Stop processing")),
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
