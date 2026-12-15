//! Searchable desktop intents. Entries contain identities, never executable text.
use crate::ui::{
    screens::profiles::{EDIT_SAVED_SETTINGS, saved_mouse_choices},
    state::{DeviceSection, RailPage, Route, sections},
};
use razinux_core::{
    ProfileId,
    device::{CapLevel, Capability, Device, DeviceId, DeviceKind},
    workspace::Workspace,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Command {
    Go(Route),
    CatalogueDevice(DeviceId),
    Profile(ProfileId),
    Macro(ProfileId),
    Rules,
    AllLightingOff,
    MatchLighting(DeviceId),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    GoTo,
    Actions,
}
pub struct Entry {
    pub command: Command,
    pub label: String,
    pub detail: String,
    pub group: Group,
    pub available: bool,
    pub reason: Option<String>,
    keywords: String,
}
impl Entry {
    fn new(
        command: Command,
        label: impl Into<String>,
        detail: impl Into<String>,
        keywords: &str,
    ) -> Self {
        Self {
            command,
            label: label.into(),
            detail: detail.into(),
            group: Group::GoTo,
            available: true,
            reason: None,
            keywords: keywords.into(),
        }
    }
}
pub fn editable_lighting(device: &Device) -> bool {
    device.level(Capability::Lighting) == CapLevel::Full
        && matches!(
            device.kind,
            DeviceKind::Mouse | DeviceKind::Keyboard | DeviceKind::Headset
        )
}
pub fn entries(devices: &[Device], workspace: &Workspace) -> Vec<Entry> {
    let mut entries = vec![];
    for (route, label, keywords) in [
        (
            Route::Page(RailPage::Gear),
            "Your gear",
            "home dashboard devices connected",
        ),
        (
            Route::Page(RailPage::Profiles),
            "Profiles",
            "saved configurations",
        ),
        (
            Route::Page(RailPage::Macros),
            "Macros",
            "record edit playback",
        ),
        (
            Route::Page(RailPage::Devices),
            "Supported devices",
            "catalogue mapping compatibility",
        ),
        (
            Route::Page(RailPage::Settings),
            "Settings",
            "theme accent preferences diagnostics permissions capture",
        ),
        (
            Route::Setup,
            "Device access setup",
            "permissions installer checks",
        ),
    ] {
        entries.push(Entry::new(Command::Go(route), label, "Page", keywords));
    }
    entries.push(Entry::new(
        Command::Rules,
        "App switching",
        "Profiles",
        "rules focused window fallback",
    ));
    for d in devices {
        if !matches!(
            d.kind,
            DeviceKind::Mouse | DeviceKind::Keyboard | DeviceKind::Headset
        ) {
            entries.push(Entry::new(
                Command::CatalogueDevice(d.id),
                format!("{} · Support", d.model),
                format!("{:?}", d.kind),
                "catalogue mapping recognised",
            ));
            continue;
        }
        for section in sections(d) {
            entries.push(Entry::new(
                Command::Go(Route::Device(d.id, section)),
                format!("{} · {}", d.model, section.label()),
                format!(
                    "{:?}{}",
                    d.kind,
                    if d.connected { "" } else { " · disconnected" }
                ),
                match section {
                    DeviceSection::Performance => "dpi sensitivity polling sensor power",
                    DeviceSection::Lighting => "light colour colors effects",
                    DeviceSection::Buttons | DeviceSection::Keys => "assignments remap hypershift",
                    DeviceSection::Audio => "microphone haptics equalizer",
                    DeviceSection::Device => "firmware information",
                    _ => "configure",
                },
            ));
        }
    }
    for p in &workspace.profiles {
        entries.push(Entry::new(
            Command::Profile(p.id),
            format!("Profile · {}", p.name),
            "Manage profile",
            "saved configuration",
        ));
        for (device, model) in saved_mouse_choices(p) {
            entries.push(Entry::new(
                Command::Go(crate::ui::screens::profiles::saved_mouse_route(p, device)),
                format!("{EDIT_SAVED_SETTINGS} · {}", p.name),
                model,
                "buttons assignments remap hypershift profile",
            ));
        }
    }
    for m in &workspace.macros {
        entries.push(Entry::new(
            Command::Macro(m.id),
            format!("Macro · {}", m.name),
            "Edit macro",
            "record playback steps",
        ));
    }
    let count = devices.iter().filter(|d| editable_lighting(d)).count();
    let mut off = Entry::new(
        Command::AllLightingOff,
        "Turn all lighting off",
        format!("Stage for {count} devices"),
        "light brightness dark disable",
    );
    off.group = Group::Actions;
    off.available = count > 0;
    off.reason = (!off.available).then(|| "No mapped lighting editor is available.".into());
    entries.push(off);
    let source = devices
        .iter()
        .find(|d| d.kind == DeviceKind::Keyboard && editable_lighting(d));
    let mut matching = Entry::new(
        Command::MatchLighting(source.map_or(ProfileId::nil(), |d| d.id)),
        "Match lighting across devices",
        source.map_or(
            "No mapped keyboard source",
            |_| "Stage the keyboard's configured colour",
        ),
        "light colour colors keyboard",
    );
    matching.group = Group::Actions;
    matching.available = source.is_some() && count > 1;
    matching.reason = (!matching.available)
        .then(|| "A mapped keyboard source and another lighting editor are required.".into());
    entries.push(matching);
    entries
}
pub fn matching<'a>(entries: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    let query = query.to_lowercase();
    let words = query.split_whitespace().collect::<Vec<_>>();
    entries
        .iter()
        .filter(|e| {
            let text = format!("{} {} {}", e.label, e.detail, e.keywords).to_lowercase();
            words.iter().all(|word| text.contains(word))
        })
        .collect()
}
#[derive(Default)]
pub struct Selection {
    pub command: Option<Command>,
}
impl Selection {
    pub fn reconcile(&mut self, entries: &[&Entry]) {
        if !entries
            .iter()
            .any(|e| e.available && Some(e.command) == self.command)
        {
            self.command = entries.iter().find(|e| e.available).map(|e| e.command);
        }
    }
    pub fn step(&mut self, entries: &[&Entry], delta: isize) {
        self.reconcile(entries);
        let available = entries.iter().filter(|e| e.available).collect::<Vec<_>>();
        if available.is_empty() {
            return;
        }
        let index = available
            .iter()
            .position(|e| Some(e.command) == self.command)
            .unwrap_or(0);
        let index = (index as isize + delta).rem_euclid(available.len() as isize) as usize;
        self.command = Some(available[index].command);
    }
}
#[derive(Default)]
pub struct PageState {
    pub(crate) scroll_y: f32,
    pub selection: Selection,
    pub focus: bool,
    pub error: Option<String>,
}
