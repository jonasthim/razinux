//! Feature-gated keyboard editor for an explicitly selected USB lab layout.

use crate::{
    native_read::ConnectionRead,
    ui::screens::{keyboard::TapOptions, keyboard_edit::KeyboardEdit},
    workspace_connection::{ServiceConfig, check_cancel},
};
use razinux_core::{
    device::{CapLevel, Capability, Connection, Device, DeviceKind, KeyDefinition, Limits},
    inventory::{UsbConnection, UsbConnectionId},
    ipc::keyboard_slot::{
        Action, Layer, MappingLayout, Observation, Outcome, Request, Selection, SlotSelection,
    },
    settings::{Assignment, KeyRemap, KeyboardSettings},
};
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    fs::File,
    io::Read,
    path::Path,
    thread,
    time::{Duration, Instant},
};

const LAYERS: [Layer; 2] = [Layer::Normal, Layer::Hypershift];
const MAX_LAYOUT_BYTES: usize = 64 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutKey {
    selector: u8,
    usage: u8,
    definition: KeyDefinition,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    model: String,
    selection: Selection,
    mapping: MappingLayout,
    geometry: Vec<LayoutKey>,
}

impl Layout {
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
        layout.selection.plan()?;
        let mut selectors = BTreeSet::new();
        let mut usages = BTreeSet::new();
        if layout.model.trim().is_empty()
            || layout.model.len() > 128
            || layout.model.chars().any(char::is_control)
            || layout.geometry.is_empty()
            || layout.geometry.iter().any(|key| {
                !selectors.insert(key.selector)
                    || !usages.insert(key.usage)
                    || !layout.selection.button_ids.contains(&key.selector)
                    || !layout
                        .mapping
                        .input_ids
                        .get(&key.selector)
                        .is_some_and(|id| id == &key.definition.code)
            })
        {
            return Err("Keyboard lab geometry does not match the slot layout".into());
        }
        Ok(layout)
    }

    fn keyboard(&self, handle: UsbConnectionId, connected: bool) -> Device {
        Device {
            id: handle,
            model: self.model.clone(),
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
                keys: self
                    .geometry
                    .iter()
                    .map(|key| key.definition.clone())
                    .collect(),
                ..Limits::default()
            },
        }
    }

    fn editor(&self, observation: Observation) -> Option<Editor> {
        let rows = observation.rows()?;
        let fully_read = self
            .mapping
            .mapping_json(&self.selection.button_ids, &rows)
            .is_ok();
        let mut options = TapOptions::default();
        let mut settings = KeyboardSettings {
            lighting: Default::default(),
            keymap: Default::default(),
            game_mode: false,
            polling_hz: 0,
            layout: String::new(),
        };
        for (index, layer) in LAYERS.into_iter().enumerate() {
            for key in &self.geometry {
                let mut usages = rows
                    .iter()
                    .filter(|row| row.key_id == key.selector)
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
                if !fully_read || usages.by_ref().count() != 2 {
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
        Some(Editor {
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
    pub fn configure(&mut self, layout: &Path) -> Result<(), String> {
        self.layout = Some(Layout::read(layout)?);
        Ok(())
    }

    pub fn accepts(&self, group: &UsbConnection) -> bool {
        self.layout.is_some() && group.is_keyboard_slot_lab_connection()
    }

    pub fn device(&self, handle: UsbConnectionId) -> Option<Device> {
        self.layout
            .as_ref()
            .map(|layout| layout.keyboard(handle, self.connection == Some(handle)))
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
        self.editor = observation.and_then(|value| self.layout.as_ref()?.editor(value));
        self.status = message;
        confirmed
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
        let source = layout
            .geometry
            .iter()
            .find(|key| key.definition.code == draft.key);
        let target = layout
            .geometry
            .iter()
            .find(|key| key.definition.code == draft.target);
        if let (Some(source), Some(target)) = (source, target) {
            self.start(
                config,
                Action::Apply {
                    edition: None,
                    observed: editor.observation.observed,
                    layout: layout.mapping.clone(),
                    key_id: source.selector,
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
            selection: SlotSelection::Explicit(layout.selection.clone()),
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
