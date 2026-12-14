//! Feature-gated keyboard editor for measured USB lab layouts.

use crate::{
    native_read::ConnectionRead,
    ui::screens::{keyboard::TapOptions, keyboard_edit::KeyboardEdit},
    workspace_connection::{ServiceConfig, check_cancel},
};
use razinux_core::{
    device::{CapLevel, Capability, Connection, Device, DeviceKind, KeyDefinition, Limits},
    inventory::{UsbConnection, UsbConnectionId},
    ipc::keyboard_slot::{
        Action, KeyboardEdition, KeyboardModel, Layer, MappingLayout, Observation, Outcome,
        ReportedSelection, Request, Selection, SlotSelection,
    },
    settings::{Assignment, KeyRemap, KeyboardSettings},
};
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    fs::File,
    io::Read,
    num::NonZeroU8,
    path::Path,
    thread,
    time::{Duration, Instant},
};

mod full_size;

const US_ENGLISH: u8 = 1;
const GERMAN: u8 = 3;
const FRENCH: u8 = 4;
const UK_ENGLISH: u8 = 6;
const NORDIC: u8 = 7;
const TURKISH: u8 = 10;
const LAYERS: [Layer; 2] = [Layer::Normal, Layer::Hypershift];
const MAX_LAYOUT_BYTES: usize = 64 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutKey {
    selector: Option<u8>,
    usage: u8,
    definition: KeyDefinition,
}

#[derive(Debug, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Layout {
    #[serde(skip)]
    Catalogue {
        selection: ReportedSelection,
        layouts: Vec<LayoutVariant>,
    },
    Explicit {
        model: String,
        selection: Selection,
        mapping: MappingLayout,
        geometry: Vec<LayoutKey>,
    },
    Reported {
        model: String,
        selection: ReportedSelection,
        layouts: Vec<LayoutVariant>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutVariant {
    keyboard_layout: u8,
    mapping: MappingLayout,
    geometry: Vec<LayoutKey>,
}

struct KeyMap<'a> {
    mapping: &'a MappingLayout,
    geometry: &'a [LayoutKey],
    selectors: &'a [u8],
}

impl Layout {
    fn catalogue(model: KeyboardModel, slot: NonZeroU8) -> Result<Self, String> {
        let mut layouts = Vec::new();
        use full_size::{IsoLegends, Position};
        for (edition, position) in [
            (US_ENGLISH, Position::Ansi),
            (GERMAN, Position::Iso(IsoLegends::German)),
            (FRENCH, Position::Iso(IsoLegends::French)),
            (UK_ENGLISH, Position::Iso(IsoLegends::English)),
            (NORDIC, Position::Iso(IsoLegends::Nordic)),
            (TURKISH, Position::Iso(IsoLegends::Turkish)),
        ] {
            if edition != US_ENGLISH && model != KeyboardModel::HuntsmanV3Pro {
                continue;
            }
            let catalogue = model
                .key_catalogue(edition)
                .ok_or("Keyboard catalogue is unavailable")?;
            layouts.push(LayoutVariant {
                keyboard_layout: edition,
                mapping: catalogue.assignment_mapping(),
                geometry: full_size::geometry(catalogue.keys, position),
            });
        }
        Ok(Self::Catalogue {
            selection: ReportedSelection { model, slot },
            layouts,
        })
    }

    fn read(path: &Path) -> Result<Self, String> {
        let mut bytes = vec![];
        File::open(path)
            .and_then(|file| {
                file.take((MAX_LAYOUT_BYTES + 1) as u64)
                    .read_to_end(&mut bytes)
            })
            .map_err(|error| error.to_string())?;
        if bytes.len() > MAX_LAYOUT_BYTES {
            return Err("Keyboard lab layout is too large".into());
        }
        let layout: Self = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
        let model = layout.model();
        if model.trim().is_empty() || model.len() > 128 || model.chars().any(char::is_control) {
            return Err("Invalid keyboard lab model name".into());
        }
        match &layout {
            Self::Catalogue { .. } => unreachable!("catalogue layouts are generated"),
            Self::Explicit {
                selection,
                mapping,
                geometry,
                ..
            } => {
                let plan = selection.plan()?;
                KeyMap {
                    mapping,
                    geometry,
                    selectors: plan.button_ids,
                }
                .validate()?;
            }
            Self::Reported {
                selection, layouts, ..
            } => {
                if layouts.is_empty() {
                    return Err(
                        "Keyboard lab requires a key map for at least one reported layout".into(),
                    );
                }
                let mut ids = BTreeSet::new();
                for variant in layouts {
                    let id = variant.keyboard_layout;
                    if !ids.insert(id) {
                        return Err(format!("Duplicate keyboard lab layout {id}"));
                    }
                    let plan = selection
                        .model
                        .slot_read(id, selection.slot)
                        .ok_or_else(|| format!("Unsupported keyboard lab layout {id}"))?;
                    KeyMap {
                        mapping: &variant.mapping,
                        geometry: &variant.geometry,
                        selectors: plan.button_ids,
                    }
                    .validate()?;
                }
            }
        }
        Ok(layout)
    }

    fn model(&self) -> &str {
        match self {
            Self::Catalogue { selection, .. } => match selection.model {
                KeyboardModel::BlackWidowV4 => "Razer BlackWidow V4",
                KeyboardModel::HuntsmanV3Pro => "Razer Huntsman V3 Pro",
            },
            Self::Explicit { model, .. } | Self::Reported { model, .. } => model,
        }
    }

    fn selection(&self) -> SlotSelection {
        match self {
            Self::Explicit { selection, .. } => SlotSelection::Explicit(selection.clone()),
            Self::Catalogue { selection, .. } | Self::Reported { selection, .. } => {
                SlotSelection::Reported(selection.clone())
            }
        }
    }

    fn key_map(&self, edition: Option<KeyboardEdition>) -> Option<KeyMap<'_>> {
        match (self, edition) {
            (
                Self::Explicit {
                    selection,
                    mapping,
                    geometry,
                    ..
                },
                None,
            ) => Some(KeyMap {
                mapping,
                geometry,
                selectors: &selection.button_ids,
            }),
            (
                Self::Catalogue { selection, layouts }
                | Self::Reported {
                    selection, layouts, ..
                },
                Some(report),
            ) => {
                let variant = layouts
                    .iter()
                    .find(|variant| variant.keyboard_layout == report.keyboard_layout)?;
                let plan = selection
                    .model
                    .slot_read(report.keyboard_layout, selection.slot)?;
                Some(KeyMap {
                    mapping: &variant.mapping,
                    geometry: &variant.geometry,
                    selectors: plan.button_ids,
                })
            }
            _ => None,
        }
    }

    fn editor(&self, observation: Observation) -> Result<Editor, String> {
        let map = self.key_map(observation.edition).ok_or_else(|| {
            observation.edition.map_or_else(
                || "Keyboard slot read returned no edition".into(),
                |report| {
                    format!(
                        "No key map is available for reported layout {}",
                        report.keyboard_layout
                    )
                },
            )
        })?;
        map.editor(observation)
    }

    fn keyboard(
        &self,
        handle: UsbConnectionId,
        connected: bool,
        edition: Option<KeyboardEdition>,
    ) -> Device {
        Device {
            id: handle,
            model: self.model().to_owned(),
            kind: DeviceKind::Keyboard,
            connection: Connection::Usb,
            connected,
            battery_pct: None,
            firmware: None,
            receiver_firmware: None,
            capabilities: [
                (Capability::Keys, CapLevel::Partial),
                (Capability::FnLayer, CapLevel::Partial),
            ]
            .into(),
            gaps: Default::default(),
            limits: Limits {
                keys: self.key_map(edition).map_or_else(Vec::new, |map| {
                    map.geometry
                        .iter()
                        .map(|key| key.definition.clone())
                        .collect()
                }),
                ..Limits::default()
            },
        }
    }
}

impl KeyMap<'_> {
    fn validate(&self) -> Result<(), String> {
        let mut selectors = BTreeSet::new();
        let mut usages = BTreeSet::new();
        if self.geometry.is_empty()
            || self.geometry.iter().any(|key| {
                !usages.insert(key.usage)
                    || !key.selector.is_some_and(|selector| {
                        selectors.insert(selector)
                            && self.selectors.contains(&selector)
                            && self
                                .mapping
                                .input_ids
                                .get(&selector)
                                .is_some_and(|id| id == &key.definition.code)
                    })
            })
        {
            return Err("Keyboard lab geometry does not match the slot layout".into());
        }
        Ok(())
    }

    fn editor(&self, observation: Observation) -> Result<Editor, String> {
        let rows = observation
            .rows()
            .ok_or("Invalid keyboard slot assignments")?;
        let fully_read = self.mapping.mapping_json(self.selectors, &rows).is_ok();
        let mut options = TapOptions::default();
        let mut settings = KeyboardSettings {
            lighting: Default::default(),
            keymap: Default::default(),
            game_mode: false,
            polling_hz: 0,
            layout: String::new(),
        };
        for (index, layer) in LAYERS.into_iter().enumerate() {
            for key in self.geometry {
                let Some(selector) = key.selector else {
                    continue;
                };
                let mut usages = rows
                    .iter()
                    .filter(|row| row.key_id == selector)
                    .filter_map(|row| row.plain_key_usage().map(|usage| (row.layer, usage)));
                let Some(current) = usages
                    .clone()
                    .find_map(|(observed_layer, usage)| (observed_layer == layer).then_some(usage))
                else {
                    continue;
                };
                let code = &key.definition.code;
                if current != key.usage
                    && let Some(target) =
                        self.geometry.iter().find(|target| target.usage == current)
                {
                    set_key(&mut settings, index, code, &target.definition.code);
                }
                if !fully_read
                    || !self.mapping.represents_both_layers(selector)
                    || usages.by_ref().count() != 2
                {
                    continue;
                }
                let choices: Vec<_> = self
                    .geometry
                    .iter()
                    .filter(|target| {
                        self.mapping
                            .supports_plain_key_change(layer, current, target.usage)
                    })
                    .map(|target| Assignment::Key(target.definition.code.clone()))
                    .collect();
                if choices.len() > 1 {
                    options[index].insert(code.clone(), choices);
                }
            }
        }
        Ok(Editor {
            observation,
            settings,
            options,
        })
    }
}

struct Editor {
    observation: Observation,
    settings: KeyboardSettings,
    options: TapOptions,
}

struct Draft {
    index: usize,
    key: String,
    target: String,
}

fn set_key(settings: &mut KeyboardSettings, index: usize, code: &str, target: &str) {
    let rows = &mut settings.keymap[index];
    rows.retain(|row| row.key != code);
    if code != target {
        rows.push(KeyRemap {
            key: code.to_owned(),
            on_tap: Assignment::Key(target.to_owned()),
            on_hold: None,
        });
    }
}

#[derive(Default)]
pub(crate) struct SlotPage {
    layout: Option<Layout>,
    connection: Option<UsbConnectionId>,
    transport: ConnectionRead<Outcome>,
    editor: Option<Editor>,
    draft: Option<Draft>,
    status: Option<String>,
}

impl SlotPage {
    pub fn configure_catalogue(&mut self, model: KeyboardModel) -> Result<(), String> {
        *self = Self {
            layout: Some(Layout::catalogue(model, NonZeroU8::new(3).unwrap())?),
            ..Self::default()
        };
        Ok(())
    }

    pub fn configure(&mut self, layout: &Path) -> Result<(), String> {
        *self = Self {
            layout: Some(Layout::read(layout)?),
            ..Self::default()
        };
        Ok(())
    }

    pub fn accepts(&self, group: &UsbConnection) -> bool {
        self.layout.is_some() && group.is_keyboard_slot_lab_connection()
    }

    pub fn device(&self, handle: UsbConnectionId) -> Option<Device> {
        let connected = self.connection == Some(handle);
        let edition = self
            .editor
            .as_ref()
            .filter(|_| connected)
            .and_then(|editor| editor.observation.edition);
        self.layout
            .as_ref()
            .map(|layout| layout.keyboard(handle, connected, edition))
    }

    pub fn poll(&mut self, current: Option<UsbConnectionId>) -> Option<bool> {
        if self.connection != current {
            self.connection = current;
            self.editor = None;
            self.draft = None;
            self.status = None;
        }
        self.transport.poll(current);
        let result = current.and_then(|id| self.transport.take_result(id))?;
        let applying = self.draft.take().is_some();
        let confirmed = match &result {
            Ok(Outcome::Applied { .. }) => Some(true),
            Ok(Outcome::RefusedUnchanged { .. }) => Some(false),
            _ => None,
        };
        let (observation, message) = match result {
            Ok(Outcome::Read { slot }) => (Some(slot), None),
            Ok(
                Outcome::ReadAnalog { .. }
                | Outcome::ActuationApplied { .. }
                | Outcome::RapidTriggerApplied { .. }
                | Outcome::ReadSnapTap { .. }
                | Outcome::SnapTapApplied { .. }
                | Outcome::SnapTapUnchanged { .. },
            ) => (None, Some("Unexpected keyboard response".into())),
            Ok(Outcome::Applied { slot }) => (Some(slot), Some("Assignment applied".into())),
            Ok(Outcome::RefusedUnchanged { slot }) => {
                (Some(slot), Some("Assignment unchanged".into()))
            }
            Ok(Outcome::StaleBaseline) => (
                None,
                Some("Stored assignment changed. Read assignments before editing again.".into()),
            ),
            Ok(Outcome::BeforeWrite { message }) => {
                (None, Some(format!("Could not apply assignment. {message}")))
            }
            Ok(Outcome::Unconfirmed { message }) => (
                None,
                Some(format!(
                    "Assignment change unconfirmed. Read assignments before editing again. {message}"
                )),
            ),
            Err(message) if applying => (
                None,
                Some(format!(
                    "Assignment change unconfirmed. Read assignments before editing again. {message}"
                )),
            ),
            Err(message) => (None, Some(message)),
        };
        let editor = observation
            .and_then(|slot| self.layout.as_ref().map(|layout| layout.editor(slot)))
            .transpose();
        match editor {
            Ok(editor) => {
                self.editor = editor;
                self.status = message;
                confirmed
            }
            Err(error) => {
                self.editor = None;
                self.status = Some(error);
                None
            }
        }
    }

    pub fn pending(&self) -> bool {
        self.transport.pending()
    }

    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    pub fn settings(&self) -> Option<(KeyboardSettings, &TapOptions)> {
        let editor = self.editor.as_ref()?;
        let mut settings = editor.settings.clone();
        if let Some(draft) = &self.draft {
            set_key(&mut settings, draft.index, &draft.key, &draft.target);
        }
        Some((settings, &editor.options))
    }

    pub fn stage(&mut self, edit: KeyboardEdit) {
        if self.pending() {
            return;
        }
        let Some(editor) = &self.editor else {
            return;
        };
        let (index, key, target) = match edit {
            KeyboardEdit::Remap {
                layer,
                key,
                tap: Assignment::Key(target),
                hold: None,
            } => (layer, key, target),
            KeyboardEdit::Reset { layer, key } => (layer, key.clone(), key),
            _ => return,
        };
        if !editor
            .options
            .get(index)
            .and_then(|keys| keys.get(&key))
            .is_some_and(|choices| choices.contains(&Assignment::Key(target.clone())))
        {
            return;
        }
        let current = editor.settings.keymap[index]
            .iter()
            .find(|row| row.key == key)
            .map_or_else(|| Assignment::Key(key.clone()), |row| row.on_tap.clone());
        self.draft =
            (current != Assignment::Key(target.clone())).then_some(Draft { index, key, target });
        self.status = None;
    }

    pub fn drafted(&self) -> bool {
        self.draft.is_some()
    }

    pub fn discard(&mut self) {
        self.draft = None;
    }

    pub fn read(&mut self, config: &ServiceConfig) {
        self.start(config, Action::Read);
    }

    pub fn apply(&mut self, config: &ServiceConfig) {
        let (Some(draft), Some(layout), Some(editor)) = (&self.draft, &self.layout, &self.editor)
        else {
            return;
        };
        let edition = editor.observation.edition;
        let Some(map) = layout.key_map(edition) else {
            return;
        };
        let source = map
            .geometry
            .iter()
            .find(|key| key.definition.code == draft.key);
        let target = map
            .geometry
            .iter()
            .find(|key| key.definition.code == draft.target);
        if let (Some(key_id), Some(target)) = (source.and_then(|key| key.selector), target) {
            self.start(
                config,
                Action::Apply {
                    edition,
                    observed: editor.observation.observed,
                    layout: (!matches!(layout, Layout::Catalogue { .. }))
                        .then(|| map.mapping.clone()),
                    key_id,
                    layer: LAYERS[draft.index],
                    usage: target.usage,
                },
            );
        }
    }

    fn start(&mut self, config: &ServiceConfig, action: Action) {
        let (Some(handle), Some(layout)) = (self.connection, self.layout.as_ref()) else {
            return;
        };
        if self.pending() {
            return;
        }
        self.status = None;
        let request = Request {
            selection: layout.selection(),
            action,
        };
        self.transport
            .start_with(handle, config, "keyboard-slot", move |client, cancelled| {
                if !client
                    .keyboard_slot_available(handle)
                    .map_err(|error| error.to_string())?
                {
                    return Err("Keyboard slot lab unavailable".into());
                }
                check_cancel(Some(cancelled))?;
                let job = client
                    .start_keyboard_slot(handle, &request)
                    .map_err(|error| error.to_string())?;
                let deadline = Instant::now() + Duration::from_secs(36);
                while Instant::now() < deadline {
                    check_cancel(Some(cancelled))?;
                    if let Some(outcome) = client
                        .poll_keyboard_slot(handle, job, &request)
                        .map_err(|error| error.to_string())?
                    {
                        return Ok(outcome);
                    }
                    thread::sleep(Duration::from_millis(80));
                }
                Err("Keyboard slot operation unconfirmed".into())
            });
    }
}
