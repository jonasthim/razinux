//! Observed USB connections group endpoints without implying mapped controls.
use super::*;
use razinux_core::inventory::{
    HidAssociation, HidTransport, InventoryPhase, InventoryView, UsbConnection,
};
fn escaped(text: &str) -> String {
    text.chars().flat_map(|c| {
        if c.is_control() || matches!(c,'\u{061c}'|'\u{200e}'|'\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') {c.escape_default().collect::<Vec<_>>()}else{vec![c]}
    }).collect()
}
fn paragraph(ui: &mut Ui, text: &str, role: FontRole, color: egui::Color32) {
    let g = w::wrapped_galley(ui, text, role, color, ui.available_width());
    let (r, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), g.size().y),
        egui::Sense::hover(),
    );
    w::accessible_galley(ui, response.id, r.min, g, color);
}
fn field(ui: &mut Ui, text: &str, role: FontRole, color: egui::Color32) {
    let (r, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), m::KEY_VALUE_HEIGHT),
        egui::Sense::hover(),
    );
    w::elided_label(ui, response.id, r, text, role, color);
}
pub fn show(ui: &mut Ui, content: Rect, view: &InventoryView, profile: &str) -> Option<HomeAction> {
    let page = content.shrink2(Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y));
    let mut action = None;
    let connections = view.usb_connections();
    let counts = counts(view, connections.as_ref().map(Vec::len).ok());
    label(
        ui,
        Id::unique("home-title"),
        page.min,
        "Your gear",
        FontRole::PageTitle,
        theme::TEXT,
    );
    let subtitle = match view.status.phase {
        InventoryPhase::Pending => "Waiting for device inventory".into(),
        InventoryPhase::Disabled => "Device discovery is disabled".into(),
        InventoryPhase::Unavailable => "Inventory unavailable".into(),
        InventoryPhase::Ready => counts.clone(),
    };
    label(
        ui,
        Id::unique("home-count"),
        page.min + Vec2::new(0., h::HEADER_SUBTITLE),
        &subtitle,
        FontRole::Body,
        theme::MUTED,
    );
    let rescan_width = w::icon_button_width(ui, "Rescan");
    let rescan = Rect::from_min_size(
        Pos2::new(
            page.right() - rescan_width,
            page.top() + h::HEADER_BUTTON_TOP,
        ),
        Vec2::new(rescan_width, theme::CONTROL_HEIGHT),
    );
    if w::labelled_icon_button(
        ui,
        Id::unique("home-rescan"),
        rescan,
        "Rescan",
        Icon::Refresh,
        false,
        w::ButtonKind::Normal,
        view.status.phase != InventoryPhase::Disabled,
    )
    .clicked()
    {
        action = Some(HomeAction::Rescan);
    }
    let setup_width = w::button_width(ui, "Check setup");
    let setup = Rect::from_min_size(
        Pos2::new(rescan.left() - h::BUTTON_GAP - setup_width, rescan.top()),
        Vec2::new(setup_width, theme::CONTROL_HEIGHT),
    );
    if w::button(
        ui,
        Id::unique("home-permissions"),
        setup,
        "Check setup",
        w::ButtonKind::Ghost,
        true,
    )
    .clicked()
    {
        action = Some(HomeAction::Setup);
    }
    let footer = Rect::from_min_max(
        Pos2::new(page.left(), page.bottom() - h::FOOTER_HEIGHT),
        page.max,
    );
    let body = Rect::from_min_max(
        Pos2::new(page.left(), page.top() + h::HEADER_HEIGHT + theme::GAP),
        Pos2::new(page.right(), footer.top() - theme::GAP),
    );
    let mut pane = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("native-inventory-body")
            .max_rect(body),
    );
    pane.set_clip_rect(body);
    egui::ScrollArea::vertical()
        .id_salt("native-inventory-scroll")
        .auto_shrink([false, false])
        .max_height(body.height())
        .show(&mut pane, |ui| {
            contents(ui, view, connections.as_deref().ok(), &counts)
        });
    w::panel_at(ui, footer, theme::RADIUS_CARD, theme::CHROME);
    let manage_width = w::button_width(ui, "Manage profiles");
    let manage = Rect::from_min_size(
        Pos2::new(
            footer.right() - m::CARD_PADDING - manage_width,
            footer.center().y - theme::CONTROL_HEIGHT / 2.,
        ),
        Vec2::new(manage_width, theme::CONTROL_HEIGHT),
    );
    let text = Rect::from_min_max(
        footer.min + Vec2::new(m::CARD_PADDING, 0.),
        Pos2::new(manage.left() - m::CARD_GAP, footer.bottom()),
    );
    w::elided_label(
        ui,
        Id::unique("native-profile-summary"),
        text,
        &format!("Active profile: {profile} · Device controls not mapped yet"),
        FontRole::Hint,
        theme::MUTED,
    );
    if w::button(
        ui,
        Id::unique("native-manage-profiles"),
        manage,
        "Manage profiles",
        w::ButtonKind::Ghost,
        true,
    )
    .clicked()
    {
        action = Some(HomeAction::Manage);
    }
    action
}

fn counts(view: &InventoryView, connections: Option<usize>) -> String {
    let interfaces = view.endpoints.len();
    let usb = match connections {
        Some(count) => format!("{count} USB device{}", if count == 1 { "" } else { "s" }),
        None => "USB grouping unavailable".into(),
    };
    let mut summary = format!(
        "{usb} · {interfaces} HID interface{} reported",
        if interfaces == 1 { "" } else { "s" }
    );
    let unresolved = view
        .endpoints
        .iter()
        .filter(|e| matches!(e.association, HidAssociation::Unresolved))
        .count();
    if unresolved != 0 {
        summary.push_str(&format!(" · {unresolved} unresolved"));
    }
    summary
}
fn contents(
    ui: &mut Ui,
    view: &InventoryView,
    connections: Option<&[UsbConnection]>,
    counts: &str,
) {
    ui.spacing_mut().item_spacing.y = theme::GAP;
    match view.status.phase {
        InventoryPhase::Unavailable => {
            w::card(ui, |ui| {
                paragraph(
                    ui,
                    "Inventory unavailable",
                    FontRole::SectionHeading,
                    theme::CAUTION,
                );
                if let Some(error) = &view.status.error {
                    paragraph(ui, &escaped(error), FontRole::Body, theme::MUTED);
                }
                paragraph(
                    ui,
                    "Rescan to request another observation. Previously reported interfaces may no longer be present.",
                    FontRole::Body,
                    theme::MUTED,
                );
            });
        }
        InventoryPhase::Disabled => {
            w::card(ui, |ui| {
                paragraph(
                    ui,
                    "Device discovery is disabled",
                    FontRole::SectionHeading,
                    theme::CAUTION,
                );
                paragraph(
                    ui,
                    "Stop the existing storage-only service before reopening Razinux to enable device discovery.",
                    FontRole::Body,
                    theme::MUTED,
                );
            });
        }
        InventoryPhase::Pending => {
            w::card(ui, |ui| {
                paragraph(
                    ui,
                    "Waiting for device inventory",
                    FontRole::SectionHeading,
                    theme::TEXT,
                );
                paragraph(
                    ui,
                    "The service is starting a metadata observation. This is separate from device control support.",
                    FontRole::Body,
                    theme::MUTED,
                );
            });
        }
        InventoryPhase::Ready if view.endpoints.is_empty() => {
            w::card(ui, |ui| {
                paragraph(
                    ui,
                    "No Razer interfaces found",
                    FontRole::EmptyTitle,
                    theme::TEXT,
                );
                paragraph(
                    ui,
                    "Connect a device or receiver and rescan. Device access is installed with the native package; Check setup provides diagnostic details.",
                    FontRole::Body,
                    theme::MUTED,
                );
            });
        }
        _ => {}
    }
    if let Some(age) = view.status.observed_ago_ms {
        let heading = if view.status.phase == InventoryPhase::Unavailable {
            "Last successful observation (cached)"
        } else {
            "Reported USB devices and interfaces"
        };
        paragraph(ui, heading, FontRole::SectionHeading, theme::TEXT);
        if view.status.phase != InventoryPhase::Ready {
            paragraph(ui, counts, FontRole::Body, theme::MUTED);
        }
        let activity = if view.status.refreshing {
            " · refreshing"
        } else {
            ""
        };
        paragraph(
            ui,
            &format!("Observed {} seconds ago{activity}", age / 1000),
            FontRole::Hint,
            theme::MUTED,
        );
        if view.status.phase == InventoryPhase::Unavailable && view.endpoints.is_empty() {
            paragraph(
                ui,
                "The last successful metadata observation was empty.",
                FontRole::Body,
                theme::MUTED,
            );
        }
    }
    if !view.endpoints.is_empty() {
        paragraph(
            ui,
            "USB devices are grouped by their observed Linux parent. Wireless child identity and configurable device controls are not mapped yet.",
            FontRole::Body,
            theme::MUTED,
        );
        if let Some(connections) = connections {
            for connection in connections {
                ui.push_id(connection.handle, |ui| usb_device(ui, connection));
            }
        } else {
            paragraph(
                ui,
                "USB grouping unavailable. Individual interfaces are shown below.",
                FontRole::Body,
                theme::CAUTION,
            );
        }
        for endpoint in &view.endpoints {
            if connections.is_none() || matches!(endpoint.association, HidAssociation::Unresolved) {
                ui.push_id(&endpoint.path, |ui| interface(ui, endpoint));
            }
        }
    }
}
fn usb_device(ui: &mut Ui, connection: &UsbConnection) {
    w::card(ui, |ui| {
        let name = connection
            .parent
            .product
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("Razer USB device");
        field(ui, &escaped(name), FontRole::SectionHeading, theme::TEXT);
        w::badge(ui, "Recognised only", w::BadgeKind::Muted);
        field(
            ui,
            &format!(
                "{:04x}:{:04x} · USB · {} HID interface{}",
                connection.parent.vendor_id,
                connection.parent.product_id,
                connection.endpoints.len(),
                if connection.endpoints.len() == 1 {
                    ""
                } else {
                    "s"
                }
            ),
            FontRole::Mono,
            theme::MUTED,
        );
        w::details(
            ui,
            Id::unique(("native-usb-details", connection.handle)),
            "Interface details",
            |ui| {
                for endpoint in &connection.endpoints {
                    ui.push_id(&endpoint.path, |ui| interface_fields(ui, endpoint));
                }
            },
        );
    });
}
fn interface(ui: &mut Ui, endpoint: &razinux_core::inventory::HidEndpoint) {
    w::card(ui, |ui| {
        interface_fields(ui, endpoint);
        w::badge(ui, "Recognised only", w::BadgeKind::Muted);
        if matches!(endpoint.association, HidAssociation::Unresolved) {
            paragraph(ui, "Ungrouped interface", FontRole::Hint, theme::MUTED);
        }
    });
}
fn interface_fields(ui: &mut Ui, endpoint: &razinux_core::inventory::HidEndpoint) {
    let product = endpoint
        .product
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("Razer HID interface");
    field(ui, &escaped(product), FontRole::SectionHeading, theme::TEXT);
    let transport = match endpoint.transport {
        HidTransport::Usb => "USB",
        HidTransport::Bluetooth => "Bluetooth",
        HidTransport::I2c => "I2C",
        HidTransport::Spi => "SPI",
        HidTransport::Unknown => "Unknown",
    };
    field(
        ui,
        &format!(
            "{:04x}:{:04x} · {transport} · interface {}",
            endpoint.vendor_id, endpoint.product_id, endpoint.interface
        ),
        FontRole::Mono,
        theme::MUTED,
    );
    let path: String = endpoint
        .path
        .iter()
        .flat_map(|b| std::ascii::escape_default(*b))
        .map(char::from)
        .collect();
    field(ui, &path, FontRole::Mono, theme::MUTED);
}
