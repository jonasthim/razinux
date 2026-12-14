//! Search commands preserve drafts and use the same guarded navigation as other UI.
use super::*;
use crate::search::Command;
impl DesktopApp {
    fn search_operations_ready(&self) -> bool {
        !self.workspace_busy()
            && !self.file_write_busy()
            && self.profile_pages.dialog.is_none()
            && self.macro_pages.dialog.is_none()
            && self.capture_pages.dialog.is_none()
            && !self.saved_mouse_assignment_editor_open()
            && !self.macro_editor.recording()
            && !self.macro_editor.testing()
            && !self.native_macro_pending()
    }
    pub fn can_open_search(&self) -> bool {
        !self.search_open && self.search_operations_ready()
    }
    pub fn open_search(&mut self) -> bool {
        if !self.can_open_search() {
            return false;
        }
        self.search_open = true;
        self.search_query.clear();
        self.search_pages = crate::search::PageState::default();
        self.search_pages.focus = true;
        true
    }
    pub fn execute_search(&mut self, command: Command) -> Result<(), String> {
        if !self.search_operations_ready() {
            return Err("Finish the current operation or dialog before using search.".into());
        }
        let devices = self.backend.devices();
        if !crate::search::entries(&devices, &self.workspace)
            .iter()
            .any(|e| e.command == command && e.available)
        {
            return Err("This search result is no longer available.".into());
        }
        match command {
            Command::Go(route) => self.search_navigate(route)?,
            Command::CatalogueDevice(id) => {
                let device = devices
                    .iter()
                    .find(|d| d.id == id)
                    .ok_or("Device is no longer available")?;
                self.search_navigate(Route::Page(RailPage::Devices))?;
                self.catalogue_pages.kind = razinux_core::catalogue::TypeFilter::All;
                self.catalogue_pages.query = device.model.clone();
            }
            Command::Profile(id) => {
                self.search_navigate(Route::Page(RailPage::Profiles))?;
                self.profile_pages.tab = crate::ui::screens::profiles::Tab::Profiles;
                self.profile_pages.focus_profile = Some(id);
            }
            Command::Rules => {
                self.search_navigate(Route::Page(RailPage::Profiles))?;
                self.profile_pages.tab = crate::ui::screens::profiles::Tab::Rules;
            }
            Command::Macro(id) => {
                if self.macro_editor.dirty() && self.macro_editor.selected != Some(id) {
                    return Err("Save or discard this macro before selecting another.".into());
                }
                self.search_navigate(Route::Page(RailPage::Macros))?;
                self.macro_editor.select(&self.workspace, id)?;
            }
            Command::AllLightingOff | Command::MatchLighting(_) => {
                self.stage_search_lighting(command, &devices)?;
            }
        }
        self.search_open = false;
        self.search_pages.error = None;
        Ok(())
    }
    fn search_navigate(&mut self, route: Route) -> Result<(), String> {
        self.navigate(route);
        if self.route == route {
            Ok(())
        } else {
            Err("The current operation could not be stopped. Finish it before navigating.".into())
        }
    }
    fn search_settings(
        &self,
        id: DeviceId,
    ) -> Result<razinux_core::settings::DeviceSettings, String> {
        self.drafts
            .get(&id)
            .map(|d| d.edited.clone())
            .or_else(|| {
                self.workspace
                    .profiles
                    .iter()
                    .find(|p| Some(p.id) == self.workspace.active_profile)
                    .and_then(|p| p.devices.get(&id))
                    .cloned()
            })
            .map(Ok)
            .unwrap_or_else(|| self.backend.read(id).map_err(|e| e.to_string()))
    }
    fn stage_search_lighting(
        &mut self,
        command: Command,
        devices: &[razinux_core::device::Device],
    ) -> Result<(), String> {
        use razinux_core::{
            device::{CapLevel, Capability, DeviceKind},
            settings::Effect,
        };
        let source = if let Command::MatchLighting(id) = command {
            let device = devices
                .iter()
                .find(|d| {
                    d.id == id
                        && d.kind == DeviceKind::Keyboard
                        && d.level(Capability::Lighting) == CapLevel::Full
                })
                .ok_or("The keyboard source is no longer mapped")?;
            let settings = self.search_settings(id)?;
            settings
                .validate_capability(device, Capability::Lighting)
                .map_err(|e| e.to_string())?;
            let colour = settings
                .lighting()
                .layers
                .iter()
                .rev()
                .find(|l| l.enabled)
                .map(|l| {
                    if l.effect == Effect::Off {
                        ([0; 3], 0)
                    } else {
                        (l.color, l.brightness_pct)
                    }
                })
                .or_else(|| {
                    settings.lighting().zones.first().map(|z| {
                        if z.effect == Effect::Off {
                            ([0; 3], 0)
                        } else {
                            (z.color, z.brightness_pct)
                        }
                    })
                })
                .unwrap_or(([0; 3], 0));
            Some((id, colour))
        } else {
            None
        };
        let mut edits = vec![];
        for device in devices.iter().filter(|d| {
            crate::search::editable_lighting(d) && source.is_none_or(|(id, _)| id != d.id)
        }) {
            let before = self.search_settings(device.id)?;
            let mut next = before.clone();
            if let Some((_, (colour, brightness))) = source {
                for zone in &mut next.lighting_mut().zones {
                    zone.color = colour;
                    zone.brightness_pct = brightness;
                }
                for layer in &mut next.lighting_mut().layers {
                    layer.color = colour;
                    layer.brightness_pct = brightness;
                }
            } else {
                for zone in &mut next.lighting_mut().zones {
                    zone.brightness_pct = 0;
                }
                for layer in &mut next.lighting_mut().layers {
                    layer.enabled = false;
                }
            }
            next.validate(device)
                .map_err(|e| format!("{}: {e}", device.model))?;
            if next != before {
                edits.push((device, before, next));
            }
        }
        // Restoration is the only backend operation here. No staged setting is sent.
        for (id, draft) in &mut self.drafts {
            draft
                .stop_preview(*id, self.backend.as_mut())
                .map_err(|e| e.to_string())?;
        }
        if let Some((first, _, _)) = edits.first() {
            self.search_navigate(Route::Device(first.id, DeviceSection::Lighting))?;
        }
        for (device, before, next) in &edits {
            self.drafts
                .entry(device.id)
                .or_insert_with(|| Draft::new(before.clone()))
                .edited = next.clone();
            if !device.connected {
                match device.kind {
                    DeviceKind::Keyboard => {
                        self.keyboard_pages.entry(device.id).or_default().edit_saved = true
                    }
                    DeviceKind::Headset => {
                        self.headset_pages.entry(device.id).or_default().edit_saved = true
                    }
                    _ => self.mouse_pages.entry(device.id).or_default().edit_saved = true,
                }
            }
        }
        self.notices.push(
            NoticeKind::Information,
            if edits.is_empty() {
                "Lighting already matches"
            } else {
                "Lighting drafts prepared"
            }
            .into(),
            format!(
                "Lighting drafts for {} devices. Review each device, then Save or Apply.",
                edits.len()
            ),
            self.started.elapsed().as_millis() as u64,
        );
        Ok(())
    }
}
