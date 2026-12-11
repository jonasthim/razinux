//! Local desktop preferences. Unknown values are preserved until explicitly replaced.
use crate::ui::theme::Accent;
use eframe::Storage;
const ACCENT_KEY: &str = "razinux.theme.accent";
const TRAY_KEY: &str = "razinux.desktop.tray";
#[derive(Default)]
pub struct UiPreferences {
    accent: Accent,
    unknown_accent: Option<String>,
    tray: bool,
}
impl UiPreferences {
    pub fn load(storage: Option<&dyn Storage>) -> Self {
        let Some(storage) = storage else {
            return Self::default();
        };
        let mut preferences = Self {
            tray: storage.get_string(TRAY_KEY).as_deref() == Some("true"),
            ..Self::default()
        };
        if let Some(value) = storage.get_string(ACCENT_KEY) {
            if let Some(accent) = Accent::ALL.into_iter().find(|accent| accent.key() == value) {
                preferences.accent = accent;
            } else {
                preferences.unknown_accent = Some(value);
            }
        }
        preferences
    }
    pub fn accent(&self) -> Accent {
        self.accent
    }
    pub fn error(&self) -> Option<&'static str> {
        self.unknown_accent.as_ref().map(|_|"The saved theme accent is not recognised. It was preserved; choose an accent to replace it.")
    }
    pub fn set_accent(&mut self, accent: Accent) {
        self.accent = accent;
        self.unknown_accent = None;
    }
    pub fn tray(&self) -> bool {
        self.tray
    }
    pub(crate) fn set_tray(&mut self, enabled: bool) {
        self.tray = enabled;
    }
    pub fn save(&self, storage: &mut dyn Storage) {
        storage.set_string(
            ACCENT_KEY,
            self.unknown_accent
                .clone()
                .unwrap_or_else(|| self.accent.key().into()),
        );
        storage.set_string(TRAY_KEY, self.tray.to_string());
    }
}
