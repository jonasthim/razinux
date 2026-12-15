use super::{
    Record, Synapse4File,
    mouse_performance::{profile_brightness, wired_performance},
    naga_bindings::import_bindings,
    naga_effect::profile_effect,
};
use crate::{
    device::DeviceId,
    settings::DeviceSettings,
    workspace::{NAGA_WIRED_PROFILE_LIMITS, ProfileBundle, SavedProfile, is_naga_model},
};
use serde_json::Value;
use std::io;

const NAGA_PRO_PRODUCT: u32 = 143;

impl Synapse4File {
    /// Resolve a template with one identifiable Naga Pro mouse entry.
    /// An ambiguous template requires an explicit device selection.
    pub fn naga_template_device(profile: &SavedProfile) -> Option<DeviceId> {
        let mut devices = profile
            .device_names
            .iter()
            .filter(|(id, model)| {
                is_naga_model(model)
                    && matches!(profile.devices.get(*id), Some(DeviceSettings::Mouse(_)))
            })
            .map(|(id, _)| *id);
        let id = devices.next()?;
        devices.next().is_none().then_some(id)
    }

    /// Copy the supported wired Naga Pro performance intent into a local draft.
    /// The caller selects the source record by zero-based index and the template device by ID.
    pub fn draft_naga_wired_profile(
        &self,
        index: usize,
        device: DeviceId,
        mut template: ProfileBundle,
    ) -> io::Result<ProfileBundle> {
        let (name, payload) = self.naga_profile(index)?;
        let limits = NAGA_WIRED_PROFILE_LIMITS;
        let profile = &mut template.profile;
        if !profile
            .device_names
            .get(&device)
            .is_some_and(|model| is_naga_model(model))
        {
            return Err(invalid(
                "Choose the Naga Pro device in the Razinux template",
            ));
        }
        let Some(DeviceSettings::Mouse(settings)) = profile.devices.get_mut(&device) else {
            return Err(invalid(
                "The selected template device has no mouse settings",
            ));
        };

        (settings.sensitivity, settings.polling_hz) =
            wired_performance(payload, limits.dpi, limits.max_stages, limits.separate_xy)?;
        profile.id = uuid::Uuid::new_v4();
        profile.name = name.to_owned();
        import_bindings(payload, device, profile)?;
        template.validate().map_err(invalid)?;
        Ok(template)
    }

    /// Draft the supported settings without associating the export with a
    /// physical device or supplying a baseline for fields outside the import.
    pub fn draft_unbound_naga_wired_profile(
        &self,
        index: usize,
        include_macros: bool,
    ) -> io::Result<ProfileBundle> {
        let (name, payload) = self.naga_profile(index)?;
        let limits = NAGA_WIRED_PROFILE_LIMITS;
        let (sensitivity, polling_hz) =
            wired_performance(payload, limits.dpi, limits.max_stages, limits.separate_xy)?;
        let quick_effect = profile_effect(payload);
        let (mut bundle, entry) = ProfileBundle::unbound_mouse(
            crate::workspace::NAGA_PRO_MODEL,
            name.into(),
            sensitivity,
            polling_hz,
            profile_brightness(payload, "brightness")?,
        );
        bundle
            .profile
            .imported_mice
            .get_mut(&entry)
            .expect("unbound mouse has just been inserted")
            .quick_effect = quick_effect;
        import_bindings(payload, entry, &mut bundle.profile)?;
        if include_macros {
            self.import_mouse_macro_links(
                payload,
                entry,
                &mut bundle,
                super::naga_bindings::Layout::Naga,
            )?;
        }
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }

    pub(super) fn naga_profile(&self, index: usize) -> io::Result<(&str, &Value)> {
        if self.product_id != NAGA_PRO_PRODUCT || self.category != "MOUSE" {
            return Err(invalid("Expected a Naga Pro product 143 profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        Ok((name, payload))
    }
}

pub(super) fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}
