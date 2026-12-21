use super::DesktopApp;
use crate::ui::{
    overlays::{self, DockAction},
    screens::{
        common::{self, PageAction, PageData},
        home::native::escaped,
        keyboard,
    },
    state::{NoticeKind, Route},
    theme::{self, metrics as m, mouse as p, shell as s},
    widgets as w,
};
use eframe::egui::{Context, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{
    device::Device,
    inventory::{InventoryPhase, UsbConnectionId},
    ipc::keyboard_slot::KeyboardModel,
    settings::DeviceSettings,
};
use std::{path::Path, time::Duration};

impl DesktopApp {
    pub fn configure_keyboard_slot_catalogue(
        &mut self,
        model: KeyboardModel,
    ) -> Result<(), String> {
        self.native_keyboard.configure_catalogue(model)
    }

    pub fn configure_keyboard_slot_acceptance(&mut self, layout: &Path) -> Result<(), String> {
        self.native_keyboard.configure(layout)
    }

    pub(super) fn keyboard_slot_connected(&self, id: UsbConnectionId) -> bool {
        self.backend
            .inventory()
            .filter(|view| view.status.phase == InventoryPhase::Ready)
            .and_then(|view| view.usb_connections().ok())
            .is_some_and(|groups| {
                groups
                    .iter()
                    .any(|group| group.handle == id && self.native_keyboard.accepts(group))
            })
    }

    pub(super) fn poll_native_keyboard(&mut self, ctx: &Context) -> Option<Device> {
        let selected = match self.route {
            Route::NativeKeyboardKeys(handle) => Some(handle),
            _ => None,
        };
        let current = selected.filter(|id| self.keyboard_slot_connected(*id));
        if let Some(applied) = self.native_keyboard.poll(current) {
            let (kind, title, detail) = if applied {
                (
                    NoticeKind::Success,
                    "Assignment applied",
                    "Device readback confirmed the change.",
                )
            } else {
                (
                    NoticeKind::Failure,
                    "Assignment unchanged",
                    "Device readback confirmed the previous assignment.",
                )
            };
            self.notices.push(
                kind,
                title.into(),
                detail.into(),
                self.started.elapsed().as_millis() as u64,
            );
        }
        if current.is_some()
            && !self.workspace_busy()
            && !self.native_reads.dpi.pending()
            && !self.native_receiver_links.pending()
            && !self.native_prefetch_pending()
            && self.native_keyboard.settings().is_none()
            && self.native_keyboard.status().is_none()
            && let Some(config) = self.native_service.as_ref()
        {
            self.native_keyboard.read(config);
        }
        if self.native_keyboard.pending() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        selected.and_then(|id| self.native_keyboard.device(id))
    }

    pub(super) fn show_native_keyboard(
        &mut self,
        ui: &mut Ui,
        window: Rect,
        content: Rect,
        device: &Device,
    ) {
        let interactive = !self.search_open && !self.workspace_busy();
        if let Some((settings, options)) = self.native_keyboard.settings() {
            let data = PageData {
                device,
                settings: &DeviceSettings::Keyboard(settings.clone()),
                profile: "",
                interactive: interactive && !self.native_keyboard.pending(),
                macros: &[],
            };
            let actions = keyboard::show_observed_keys(
                ui,
                content,
                &data,
                &settings,
                self.keyboard_pages.entry(device.id).or_default(),
                options,
            );
            if data.interactive {
                for action in actions {
                    if let PageAction::Keyboard(edit) = action {
                        self.native_keyboard.stage(edit);
                    }
                }
            }
        } else {
            let rect = common::body_rect(content);
            let id = Id::unique(("observed-keyboard", device.id));
            common::header(
                ui,
                rect,
                id,
                "Keys",
                "Select a key to change what it does. A dot marks remapped keys.",
                false,
            );
            let start = rect.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT);
            let card =
                Rect::from_min_size(start, Vec2::new(rect.width(), m::KEYBOARD_STAGE_HEIGHT));
            common::panel(ui, card);
            let inner = card.shrink(m::CARD_PADDING);
            let label = if self.native_keyboard.pending() {
                "Reading assignments…"
            } else {
                "Refresh assignments"
            };
            let button = Rect::from_min_size(
                inner.min,
                Vec2::new(w::button_width(ui, label), theme::CONTROL_HEIGHT),
            );
            if w::button(
                ui,
                id.with("read"),
                button,
                label,
                w::ButtonKind::Normal,
                device.connected
                    && interactive
                    && !self.native_keyboard.pending()
                    && self.native_service.is_some(),
            )
            .clicked()
                && let Some(config) = &self.native_service
            {
                self.native_keyboard.read(config);
            }
            let message = if device.connected {
                self.native_keyboard.status()
            } else {
                Some("Not connected")
            };
            if let Some(message) = message {
                common::paragraph(
                    ui,
                    id.with("read-status"),
                    Rect::from_min_max(
                        Pos2::new(inner.left(), button.bottom() + theme::GAP),
                        inner.max,
                    ),
                    &escaped(message),
                );
            }
        }
        if interactive && self.native_keyboard.drafted() {
            let bounds = Rect::from_min_max(
                Pos2::new(window.left() + theme::RAIL, content.top()),
                window.max,
            );
            match overlays::device_apply_dock(ui, bounds, self.native_keyboard.pending()) {
                Some(DockAction::Discard) => self.native_keyboard.discard(),
                Some(DockAction::Apply) => {
                    if let Some(config) = &self.native_service {
                        self.native_keyboard.apply(config);
                    }
                }
                _ => {}
            }
        }
    }
}
