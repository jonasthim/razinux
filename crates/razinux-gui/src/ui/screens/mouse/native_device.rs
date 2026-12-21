use super::*;
use crate::{native_read::ConnectionRead, ui::screens::home::HomeAction};
use razinux_core::{
    inventory::{InventoryPhase, UsbConnection},
    ipc::{NagaBatteryObservation, NagaOnboardObservation},
};

pub(crate) fn show(
    ui: &mut Ui,
    content: Rect,
    device: &Device,
    phase: Option<InventoryPhase>,
    reads: (
        &ConnectionRead<NagaOnboardObservation>,
        &ConnectionRead<NagaBatteryObservation>,
    ),
    connection: Option<&UsbConnection>,
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    selection: &mut crate::native_onboard::Selection,
) -> Option<HomeAction> {
    let (read, battery) = reads;
    let rect = body_rect(content);
    if !device.connected {
        return super::native_performance::unavailable(ui, rect, phase);
    }

    let mut readback_rows = Vec::new();
    let (slots, detail) = match read.result(device.id) {
        Some(Ok(observation)) => {
            let ids = observation.profiles.ids();
            let list = if ids.is_empty() {
                "—".into()
            } else {
                ids.iter().map(u8::to_string).collect::<Vec<_>>().join(", ")
            };
            readback_rows = vec![
                ("Active profile ID", observation.active_id.to_string()),
                ("Reported profile IDs", list),
            ];
            let detail = format!(
                "Returned IDs: {} · Profile list header: {}",
                ids.len(),
                observation.profiles.reported_total,
            );
            (Some(slot_usage(observation)), Some(detail))
        }
        Some(Err(error)) => (Some("Read unavailable".into()), Some(error.into())),
        None => (None, None),
    };
    super::super::device::show_hardware(ui, rect, device, None, slots.as_deref(), &readback_rows);

    let enabled = !read.pending() && !battery.pending();
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    let enabled = enabled && !selection.applying();
    let mut right = rect.right();
    let top = rect.top() + m::CARD_PADDING;
    if connection.is_some_and(UsbConnection::supports_naga_onboard_read) {
        let caption = if read.pending() {
            "Reading…"
        } else {
            "Refresh on-board slots"
        };
        let size = Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT);
        let button = Rect::from_min_size(Pos2::new(right - size.x, top), size);
        let response = w::button(
            ui,
            Id::unique(("onboard-read", device.id)),
            button,
            caption,
            w::ButtonKind::Normal,
            enabled,
        );
        let response = if let Some(detail) = detail {
            response.on_hover_text(detail)
        } else {
            response
        };
        if response.clicked() {
            return Some(HomeAction::ReadOnboard(device.id));
        }
        right = button.left() - theme::GAP;
    }
    if !connection.is_some_and(UsbConnection::supports_naga_battery_read) {
        return None;
    }

    let battery_result = battery.result(device.id);
    let battery_caption = if battery.pending() {
        "Reading battery…"
    } else if matches!(battery_result, Some(Err(_))) {
        "Retry battery read"
    } else {
        "Refresh battery"
    };
    let battery_size = Vec2::new(w::button_width(ui, battery_caption), theme::CONTROL_HEIGHT);
    let battery_button = Rect::from_min_size(Pos2::new(right - battery_size.x, top), battery_size);
    let battery_response = w::button(
        ui,
        Id::unique(("battery-read", device.id)),
        battery_button,
        battery_caption,
        w::ButtonKind::Normal,
        enabled,
    );
    let battery_response = match battery_result {
        Some(Ok(observation)) if observation.charging_raw == 0 => {
            battery_response.on_hover_text("Not charging")
        }
        Some(Ok(observation)) if observation.charging_raw == 1 => {
            battery_response.on_hover_text("Charging")
        }
        Some(Ok(observation)) => battery_response.on_hover_text(format!(
            "Reported charging code {}",
            observation.charging_raw
        )),
        Some(Err(error)) => battery_response.on_hover_text(error),
        None => battery_response,
    };
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    if let Some(Ok(observation)) = read.result(device.id)
        && let Some(ids) = observation.occupied_ids().filter(|ids| ids.len() > 1)
        && selection.available(device.id)
    {
        let choices = ids
            .iter()
            .map(|&id| (id, format!("Profile {id}")))
            .collect::<Vec<_>>();
        let choices = choices
            .iter()
            .map(|(id, label)| (*id, label.as_str()))
            .collect::<Vec<_>>();
        let mut selected = selection
            .draft(device.id)
            .map_or(observation.active_id, |draft| draft.target);
        let width = theme::mouse::ONBOARD_PROFILE_WIDTH;
        let field = Rect::from_min_size(
            Pos2::new(battery_button.left() - theme::GAP - width, top),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        let id = Id::unique(("onboard-selection", device.id));
        let response = crate::ui::screens::common::scope(ui, field, id, |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                w::dropdown(
                    ui,
                    id.with("choice"),
                    "On-board profile",
                    &mut selected,
                    &choices,
                    width,
                )
            })
            .inner
        });
        if response.changed() {
            selection.stage(device.id, observation, selected);
        }
    }
    battery_response
        .clicked()
        .then_some(HomeAction::ReadBattery(device.id))
}

fn slot_usage(observation: &NagaOnboardObservation) -> String {
    let NagaOnboardObservation {
        count, capacity, ..
    } = observation;
    match capacity {
        Some(capacity) if count <= capacity => format!("{count} of {capacity} used"),
        Some(capacity) => format!("{count} reported · {capacity} maximum"),
        None => format!("{count} used"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::ipc::ProfileListObservation;

    #[test]
    fn slot_usage_uses_the_count_and_capacity_with_an_incomplete_list() {
        let mut observation = NagaOnboardObservation {
            firmware: [2, 1],
            extended_firmware: None,
            active_id: 1,
            count: 1,
            capacity: Some(5),
            profiles: ProfileListObservation {
                reported_total: 5,
                returned: vec![1],
            },
        };
        assert_eq!(slot_usage(&observation), "1 of 5 used");
        observation.count = 6;
        assert_eq!(slot_usage(&observation), "6 reported · 5 maximum");
        observation.capacity = None;
        assert_eq!(slot_usage(&observation), "6 used");
    }
}
