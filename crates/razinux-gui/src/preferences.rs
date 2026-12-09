//! Local desktop preferences. Unknown values are preserved until explicitly replaced.
use crate::ui::theme::Accent;
use eframe::Storage;
const ACCENT_KEY: &str = "razinux.theme.accent";
#[derive(Default)]
pub struct UiPreferences {
    accent: Accent,
    unknown_accent: Option<String>,
}
impl UiPreferences {
    pub fn load(storage: Option<&dyn Storage>) -> Self {
        let Some(value) = storage.and_then(|s| s.get_string(ACCENT_KEY)) else {
            return Self::default();
        };
        match Accent::ALL.into_iter().find(|accent| accent.key() == value) {
            Some(accent) => Self {
                accent,
                unknown_accent: None,
            },
            None => Self {
                accent: Accent::default(),
                unknown_accent: Some(value),
            },
        }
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
    pub fn save(&self, storage: &mut dyn Storage) {
        storage.set_string(
            ACCENT_KEY,
            self.unknown_accent
                .clone()
                .unwrap_or_else(|| self.accent.key().into()),
        );
    }
}
