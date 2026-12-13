use super::{Record, Synapse4File, naga_key_bindings::import_keys_and_layer_triggers};
use crate::{
    device::{DeviceId, Range},
    settings::{DeviceSettings, Sensitivity},
    workspace::{ImportedNagaProfile, ProfileBundle, SavedProfile},
};
use razinux_protocol::naga_pro::{PollingRate, stages};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, io};

const NAGA_PRO_PRODUCT: u32 = 143;
const NAGA_PRO_MODEL: &str = "Razer Naga Pro";
const MAX_STAGES: usize = 5;
const DPI_RANGE: Range = Range {
    min: stages::DPI_MIN,
    max: stages::DPI_MAX,
    step: stages::DPI_STEP,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Performance {
    dpi_stages: StageBank,
    polling_rate: u16,
}

#[derive(Deserialize)]
struct StageBank {
    stages: Vec<Stage>,
    active: usize,
    enable: bool,
    count: usize,
}

#[derive(Deserialize)]
struct Stage {
    x: u16,
    y: u16,
    independent: bool,
    visible: bool,
}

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

        (settings.sensitivity, settings.polling_hz) = wired_performance(payload)?;
        profile.id = uuid::Uuid::new_v4();
        profile.name = name.to_owned();
        import_keys_and_layer_triggers(payload, device, profile)?;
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
        let (sensitivity, polling_hz) = wired_performance(payload)?;
        let entry = DeviceId::new_v4();
        let mut bundle = ProfileBundle {
            profile: SavedProfile {
                id: uuid::Uuid::new_v4(),
                name: name.into(),
                description: String::new(),
                devices: BTreeMap::new(),
                device_names: BTreeMap::new(),
                imported_naga: BTreeMap::from([(
                    entry,
                    ImportedNagaProfile {
                        model: NAGA_PRO_MODEL.into(),
                        sensitivity,
                        polling_hz,
                        target: None,
                    },
                )]),
                mouse_macros: BTreeMap::new(),
                mouse_keys: BTreeMap::new(),
                mouse_layer_triggers: BTreeMap::new(),
            },
            macros: Vec::new(),
        };
        import_keys_and_layer_triggers(payload, entry, &mut bundle.profile)?;
        if include_macros {
            self.import_naga_macro_links(payload, entry, &mut bundle)?;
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

fn is_naga_model(model: &str) -> bool {
    model.eq_ignore_ascii_case(NAGA_PRO_MODEL) || model.eq_ignore_ascii_case("Naga Pro")
}

fn wired_performance(payload: &Value) -> io::Result<(Sensitivity, u16)> {
    let performance = Performance::deserialize(payload)?;
    let rate = performance.polling_rate;
    if ![PollingRate::Hz125, PollingRate::Hz500, PollingRate::Hz1000]
        .into_iter()
        .any(|supported| rate == supported.hertz())
    {
        return Err(invalid("Unsupported wired polling rate for the Naga Pro"));
    }
    Ok((performance.dpi_stages.into_sensitivity()?, rate))
}

impl StageBank {
    fn into_sensitivity(self) -> io::Result<Sensitivity> {
        if !self.enable || self.stages.iter().any(|stage| !stage.visible) {
            return Err(invalid(
                "The Synapse profile has a disabled or hidden DPI stage",
            ));
        }
        let Some(first) = self.stages.first() else {
            return Err(invalid("The Synapse profile has no DPI stages"));
        };
        if self.count != self.stages.len() || self.count > MAX_STAGES {
            return Err(invalid("Unexpected number of Naga Pro DPI stages"));
        }
        let Some(active) = self
            .active
            .checked_sub(1)
            .filter(|&index| index < self.count)
        else {
            return Err(invalid(
                "The Synapse profile has an invalid active DPI stage",
            ));
        };
        let separate_xy = first.independent;
        if self.stages.iter().any(|stage| {
            stage.independent != separate_xy
                || !DPI_RANGE.contains(stage.x)
                || !DPI_RANGE.contains(stage.y)
                || (!separate_xy && stage.x != stage.y)
        }) {
            return Err(invalid(
                "The Synapse profile has unsupported DPI stage values or axis modes",
            ));
        }
        let stages = self
            .stages
            .into_iter()
            .map(|stage| [stage.x, stage.y])
            .collect();
        Ok(Sensitivity {
            stages,
            active,
            separate_xy,
        })
    }
}

pub(super) fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}
