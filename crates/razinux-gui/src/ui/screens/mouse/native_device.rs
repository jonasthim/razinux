use super::*;
use crate::{native_read::ConnectionRead, ui::screens::home::HomeAction};
use razinux_core::{inventory::InventoryPhase, ipc::NagaOnboardObservation};

pub(crate) fn show(
    ui: &mut Ui,
    content: Rect,
    device: &Device,
    phase: Option<InventoryPhase>,
    read: &ConnectionRead<NagaOnboardObservation>,
    can_read: bool,
) -> Option<HomeAction> {
    let rect = body_rect(content);
    if !device.connected {
        return super::native_performance::unavailable(ui, rect, phase);
    }

    let (slots, detail) = match read.result(device.id) {
        Some(Ok(observation)) => {
            let list_status = if observation.profiles.is_complete() {
                "All reported IDs received"
            } else {
                "Profile ID list incomplete"
            };
            let detail = format!(
                "Active profile ID {} · {list_status}",
                observation.active_id
            );
            (Some(slot_usage(observation)), Some(detail))
        }
        Some(Err(error)) => (Some("Read unavailable".into()), Some(error.into())),
        None => (None, None),
    };
    super::super::device::show_hardware(ui, rect, device, None, slots.as_deref());

    let caption = if read.pending() {
        "Reading…"
    } else {
        "Read on-board slots"
    };
    let size = Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT);
    let button = Rect::from_min_size(
        Pos2::new(rect.right() - size.x, rect.top() + m::CARD_PADDING),
        size,
    );
    let response = w::button(
        ui,
        Id::unique(("onboard-read", device.id)),
        button,
        caption,
        w::ButtonKind::Primary,
        can_read && !read.pending(),
    );
    let response = if let Some(detail) = detail {
        response.on_hover_text(detail)
    } else {
        response
    };
    response
        .clicked()
        .then_some(HomeAction::ReadOnboard(device.id))
}

fn slot_usage(observation: &NagaOnboardObservation) -> String {
    let NagaOnboardObservation {
        count, capacity, ..
    } = observation;
    if count <= capacity {
        format!("{count} of {capacity} used")
    } else {
        format!("{count} reported · {capacity} maximum")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::ipc::ProfileListObservation;

    #[test]
    fn slot_usage_uses_the_count_and_capacity_with_an_incomplete_list() {
        let mut observation = NagaOnboardObservation {
            active_id: 1,
            count: 1,
            capacity: 5,
            profiles: ProfileListObservation {
                reported_total: 5,
                returned: vec![1],
            },
        };
        assert_eq!(slot_usage(&observation), "1 of 5 used");
        observation.count = 6;
        assert_eq!(slot_usage(&observation), "6 reported · 5 maximum");
    }
}
