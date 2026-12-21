//! Observed USB connections group endpoints without implying mapped controls.
use super::*;
use crate::{
    native_dpi::DpiRead,
    native_receiver_links::{ReceiverLink, ReceiverLinks},
    workspace_connection::ServiceConfig,
};
use razinux_core::audio_inventory::{UsbPlaybackDevice, saved_usb_audio_model};
use razinux_core::catalogue::reference_usb_model;
use razinux_core::inventory::{
    HidAssociation, HidTransport, InventoryPhase, InventoryView, NAGA_PRO_RECEIVER_PID,
    UsbConnection,
};
use razinux_core::workspace::ProfileBundle;
pub(crate) fn escaped(text: &str) -> String {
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
fn shows_as_receiver(connection: &UsbConnection, link: ReceiverLink) -> bool {
    connection.parent.product_id == NAGA_PRO_RECEIVER_PID && link != ReceiverLink::Active
}

pub(crate) struct GearSource<'a> {
    pub view: &'a InventoryView,
    pub profile: &'a str,
    pub audio: &'a [UsbPlaybackDevice],
    pub audio_error: Option<&'a str>,
    pub config: Option<&'a ServiceConfig>,
    pub can_start_reads: bool,
}

pub(crate) fn show(
    ui: &mut Ui,
    content: Rect,
    source: GearSource<'_>,
    dpi: &mut DpiRead,
    receiver_links: &mut ReceiverLinks,
) -> Option<HomeAction> {
    let GearSource {
        view,
        profile,
        config,
        ..
    } = source;
    let page = content.shrink2(Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y));
    let mut action = None;
    let connections = view.usb_connections();
    let ready = view.status.phase == InventoryPhase::Ready;
    if ready {
        receiver_links.update(
            connections.as_deref().unwrap_or_default(),
            config,
            source.can_start_reads && !dpi.pending() && !view.status.refreshing,
        );
    } else {
        receiver_links.clear();
    }
    let mut candidates = Vec::new();
    if ready && let Ok(groups) = &connections {
        let matched = receiver_links.matching_receivers(groups);
        candidates.extend(
            groups
                .iter()
                .filter(|group| {
                    group.supports_mouse_dpi_read()
                        && !shows_as_receiver(group, receiver_links.state(group.handle))
                        && !matched.values().any(|receiver| *receiver == group.handle)
                })
                .map(|group| group.handle),
        );
    }
    dpi.update_gear(
        &candidates,
        config,
        source.can_start_reads && !view.status.refreshing && !receiver_links.pending(),
    );
    let counts = counts(view, connections.as_deref().ok(), source.audio);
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
            if let Some(read) = contents(
                ui,
                &source,
                connections.as_deref().ok(),
                &counts,
                dpi,
                receiver_links,
            ) {
                action = Some(read);
            }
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
        &format!("Active profile: {profile}"),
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

fn counts(
    view: &InventoryView,
    connections: Option<&[UsbConnection]>,
    audio: &[UsbPlaybackDevice],
) -> String {
    let interfaces = view.endpoints.len();
    let usb = match connections {
        Some(connections) => {
            let count = connections.len()
                + audio
                    .iter()
                    .filter(|device| {
                        !connections
                            .iter()
                            .any(|connection| connection.parent.same_connection(&device.parent))
                    })
                    .count();
            format!(
                "{count} USB connection{}",
                if count == 1 { "" } else { "s" }
            )
        }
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
    if !audio.is_empty() {
        let count = audio.len();
        summary.push_str(&format!(
            " · {count} audio playback device{}",
            if count == 1 { "" } else { "s" }
        ));
    }
    summary
}
fn contents(
    ui: &mut Ui,
    source: &GearSource<'_>,
    connections: Option<&[UsbConnection]>,
    counts: &str,
    dpi: &DpiRead,
    receiver_links: &ReceiverLinks,
) -> Option<HomeAction> {
    let view = source.view;
    let audio = source.audio;
    let can_read = view.status.phase == InventoryPhase::Ready && source.config.is_some();
    let can_audio = source.config.is_some();
    let mut action = None;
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
        InventoryPhase::Ready
            if view.endpoints.is_empty() && audio.is_empty() && source.audio_error.is_none() =>
        {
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
    if view.status.phase == InventoryPhase::Ready
        && let Some(error) = source.audio_error
    {
        paragraph(
            ui,
            &format!("Audio playback discovery: {}", escaped(error)),
            FontRole::Hint,
            theme::MUTED,
        );
    }
    if let Some(age) = view.status.observed_ago_ms {
        let heading = if view.status.phase == InventoryPhase::Unavailable {
            "Last successful observation (cached)"
        } else {
            "Reported USB connections and interfaces"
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
        if let Some(connections) = connections {
            let matched = receiver_links.matching_receivers(connections);
            let (receivers, devices): (Vec<_>, Vec<_>) = connections
                .iter()
                .filter(|connection| !matched.values().any(|id| *id == connection.handle))
                .map(|connection| (connection, receiver_links.state(connection.handle)))
                .partition(|(connection, link)| shows_as_receiver(connection, *link));
            for (connection, link) in devices {
                let alternate = matched.get(&connection.handle).and_then(|receiver| {
                    connections
                        .iter()
                        .find(|candidate| candidate.handle == *receiver)
                });
                if let Some(selected) = ui
                    .push_id(connection.handle, |ui| {
                        usb_device(
                            ui,
                            UsbCard {
                                connection,
                                alternate,
                                link,
                                audio: audio.iter().find(|device| {
                                    device.parent.same_connection(&connection.parent)
                                }),
                            },
                            dpi,
                            receiver_links,
                            can_read,
                            can_audio,
                        )
                    })
                    .inner
                {
                    action = Some(selected);
                }
            }
            if !receivers.is_empty() {
                w::details(
                    ui,
                    Id::unique("native-usb-receivers"),
                    "USB receivers",
                    |ui| {
                        for (connection, link) in receivers {
                            if let Some(selected) = ui
                                .push_id(connection.handle, |ui| {
                                    usb_device(
                                        ui,
                                        UsbCard {
                                            connection,
                                            alternate: None,
                                            link,
                                            audio: audio.iter().find(|device| {
                                                device.parent.same_connection(&connection.parent)
                                            }),
                                        },
                                        dpi,
                                        receiver_links,
                                        can_read,
                                        can_audio,
                                    )
                                })
                                .inner
                            {
                                action = Some(selected);
                            }
                        }
                    },
                );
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
    for device in audio.iter().filter(|device| {
        !connections.is_some_and(|connections| {
            connections
                .iter()
                .any(|connection| connection.parent.same_connection(&device.parent))
        })
    }) {
        if let Some(selected) = ui
            .push_id(&device.parent.generation, |ui| {
                audio_device(ui, device, can_audio)
            })
            .inner
        {
            action = Some(selected);
        }
    }
    action
}

struct UsbCard<'a> {
    connection: &'a UsbConnection,
    alternate: Option<&'a UsbConnection>,
    link: ReceiverLink,
    audio: Option<&'a UsbPlaybackDevice>,
}

fn usb_device(
    ui: &mut Ui,
    card: UsbCard<'_>,
    dpi: &DpiRead,
    receiver_links: &ReceiverLinks,
    can_read: bool,
    can_audio: bool,
) -> Option<HomeAction> {
    let UsbCard {
        connection,
        alternate,
        link,
        audio,
    } = card;
    w::card(ui, |ui| {
        let name = connection
            .parent
            .product
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                reference_usb_model(connection.parent.vendor_id, connection.parent.product_id)
                    .and_then(|model| model.name)
            })
            .unwrap_or("Razer USB device");
        let receiver = connection.parent.product_id == NAGA_PRO_RECEIVER_PID;
        let receiver_only = shows_as_receiver(connection, link);
        let configurable = !receiver_only && connection.supports_mouse_dpi_read();
        let name = if receiver_only {
            "Razer Naga Pro wireless dongle".into()
        } else {
            escaped(name)
        };
        field(ui, &name, FontRole::SectionHeading, theme::TEXT);
        let action = ui
            .horizontal_wrapped(|ui| {
                let support = if configurable
                    || audio.is_some_and(|device| saved_usb_audio_model(&device.parent).is_some())
                {
                    Support::PartlyMapped
                } else {
                    Support::RecognisedOnly
                };
                let (label, kind) = support_label(support);
                w::badge(ui, label, kind);
                if receiver {
                    let label = match link {
                        ReceiverLink::Active => "Mouse linked",
                        ReceiverLink::Inactive => "No active mouse link",
                        ReceiverLink::Unknown => "Mouse link unknown",
                    };
                    w::badge(ui, label, w::BadgeKind::Muted);
                }
                let audio_action = audio.and_then(|device| configure_audio(ui, device, can_audio));
                if audio_action.is_some() {
                    return audio_action;
                }
                if receiver_only {
                    if receiver_links.firmware_pending(connection.handle) {
                        w::hint(ui, "Reading firmware…");
                    }
                    return None;
                }
                if !configurable {
                    let vendor = connection.parent.vendor_id;
                    let product = connection.parent.product_id;
                    let action = if ProfileBundle::mouse_stock_for_usb(vendor, product).is_some() {
                        HomeAction::ConfigureSavedMouse(connection.handle)
                    } else if ProfileBundle::keyboard_stock_for_usb(vendor, product).is_some() {
                        HomeAction::ConfigureSavedKeyboard(connection.handle)
                    } else {
                        razinux_core::workspace::SavedMatModel::from_usb(vendor, product)?;
                        HomeAction::ConfigureSavedMat(connection.handle)
                    };
                    let caption = crate::ui::screens::profiles::EDIT_SAVED_SETTINGS;
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT),
                        egui::Sense::hover(),
                    );
                    return w::button(
                        ui,
                        Id::unique(("native-saved-profile", connection.handle)),
                        rect,
                        caption,
                        w::ButtonKind::Normal,
                        can_read,
                    )
                    .clicked()
                    .then_some(action);
                }
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(w::button_width(ui, "Configure"), theme::CONTROL_HEIGHT),
                    egui::Sense::hover(),
                );
                let configure = w::button(
                    ui,
                    Id::unique(("native-configure", connection.handle)),
                    rect,
                    "Configure",
                    w::ButtonKind::Normal,
                    can_read,
                );
                if dpi.selected() == Some(connection.handle) && dpi.reading() {
                    w::hint(ui, "Reading performance…");
                }
                configure
                    .clicked()
                    .then_some(HomeAction::OpenPerformance(connection.handle))
            })
            .inner;
        if !receiver_only && let Some(result) = dpi.gear_result(connection.handle) {
            match result {
                Ok(reading) => {
                    w::key_value(
                        ui,
                        "Active settings",
                        &performance_summary(connection, reading),
                    );
                }
                Err(error) => {
                    let message = format!("Could not read sensitivity stages: {}", escaped(error));
                    paragraph(ui, &message, FontRole::Body, theme::CAUTION);
                }
            }
        }
        if receiver_only && let Some(result) = receiver_links.firmware_result(connection.handle) {
            match result {
                Ok([major, minor, internal, reserved]) => {
                    w::key_value(
                        ui,
                        "Dongle firmware",
                        &format!("{major}.{minor}.{internal}.{reserved}"),
                    );
                }
                Err(error) => {
                    let message = format!("Could not read dongle firmware: {}", escaped(error));
                    paragraph(ui, &message, FontRole::Body, theme::CAUTION);
                }
            }
        }
        connection_summary(ui, connection);
        if let Some(audio) = audio {
            audio_summary(ui, audio);
        }
        w::details(
            ui,
            Id::unique(("native-usb-details", connection.handle)),
            "Interface details",
            |ui| {
                for endpoint in &connection.endpoints {
                    ui.push_id(&endpoint.path, |ui| interface_fields(ui, endpoint));
                }
                if let Some(alternate) = alternate {
                    connection_summary(ui, alternate);
                    for endpoint in &alternate.endpoints {
                        ui.push_id(&endpoint.path, |ui| interface_fields(ui, endpoint));
                    }
                }
            },
        );
        action
    })
    .inner
}
fn audio_device(ui: &mut Ui, device: &UsbPlaybackDevice, can_audio: bool) -> Option<HomeAction> {
    w::card(ui, |ui| {
        let model = saved_usb_audio_model(&device.parent);
        let name = model
            .map(|model| model.name())
            .or(device.parent.product.as_deref())
            .filter(|name| !name.is_empty())
            .unwrap_or("Razer USB audio device");
        field(ui, &escaped(name), FontRole::SectionHeading, theme::TEXT);
        let action = ui
            .horizontal_wrapped(|ui| {
                let support = if model.is_some() {
                    Support::PartlyMapped
                } else {
                    Support::RecognisedOnly
                };
                let (label, kind) = support_label(support);
                w::badge(ui, label, kind);
                configure_audio(ui, device, can_audio)
            })
            .inner;
        field(
            ui,
            &format!(
                "{:04x}:{:04x} · USB",
                device.parent.vendor_id, device.parent.product_id
            ),
            FontRole::Mono,
            theme::MUTED,
        );
        audio_summary(ui, device);
        action
    })
    .inner
}

fn configure_audio(ui: &mut Ui, device: &UsbPlaybackDevice, enabled: bool) -> Option<HomeAction> {
    saved_usb_audio_model(&device.parent)?;
    let label = "Configure audio";
    let rect = ui
        .allocate_exact_size(
            Vec2::new(w::button_width(ui, label), theme::CONTROL_HEIGHT),
            egui::Sense::hover(),
        )
        .0;
    w::button(
        ui,
        Id::unique(("native-configure-audio", &device.parent.generation)),
        rect,
        label,
        w::ButtonKind::Normal,
        enabled,
    )
    .clicked()
    .then(|| HomeAction::ConfigureAudio(device.parent.clone()))
}

fn audio_summary(ui: &mut Ui, device: &UsbPlaybackDevice) {
    let sinks = device.sink_count;
    field(
        ui,
        &format!(
            "USB audio · {sinks} playback sink{} · {} stereo",
            if sinks == 1 { "" } else { "s" },
            device.stereo_sinks
        ),
        FontRole::Mono,
        theme::MUTED,
    );
}

fn connection_summary(ui: &mut Ui, connection: &UsbConnection) {
    let transport = reference_usb_model(connection.parent.vendor_id, connection.parent.product_id)
        .map_or(Connection::Usb, |model| model.connection);
    field(
        ui,
        &format!(
            "{:04x}:{:04x} · {} · {} HID interface{}",
            connection.parent.vendor_id,
            connection.parent.product_id,
            connection_label(transport),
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
}

pub(crate) fn dpi_button(
    ui: &mut Ui,
    id: Id,
    connection: &UsbConnection,
    dpi: &DpiRead,
    can_read: bool,
) -> bool {
    let pending = dpi.selected() == Some(connection.handle) && dpi.reading();
    let label = match (connection.supports_naga_polling_read(), pending) {
        (true, true) => "Reading performance…",
        (true, false) => "Refresh performance",
        (false, true) => "Reading sensitivity stages…",
        (false, false) => "Refresh sensitivity stages",
    };
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(w::button_width(ui, label), theme::CONTROL_HEIGHT),
        egui::Sense::hover(),
    );
    w::button(
        ui,
        id,
        rect,
        label,
        w::ButtonKind::Normal,
        can_read && !dpi.pending(),
    )
    .clicked()
}

pub(crate) fn polling_readout(
    connection: &UsbConnection,
    reading: &razinux_core::ipc::DpiObservation,
) -> Option<String> {
    if let Some(rate) = reading.device_polling_rate {
        return Some(format!("{} Hz", rate.hertz()));
    }
    connection.supports_naga_polling_read().then(|| {
        reading.profile_one_polling_rate.map_or_else(
            || "Unavailable".to_owned(),
            |rate| format!("{} Hz · Profile 1", rate.hertz()),
        )
    })
}

fn performance_summary(
    connection: &UsbConnection,
    reading: &razinux_core::ipc::DpiObservation,
) -> String {
    let bank = &reading.bank;
    let active = super::super::mouse::native_performance::standard_stage_layout(bank, connection)
        .then(|| usize::from(bank.active_stage).checked_sub(1))
        .flatten()
        .and_then(|index| bank.stages.get(index));
    let sensitivity = if let Some(stage) = active {
        let dpi = if stage.x == stage.y {
            stage.x.to_string()
        } else {
            format!("{} × {}", stage.x, stage.y)
        };
        format!("{dpi} DPI · Stage {}", stage.id)
    } else {
        format!(
            "{} reported stage{}",
            bank.stages.len(),
            if bank.stages.len() == 1 { "" } else { "s" }
        )
    };
    if let Some(rate) = polling_readout(connection, reading) {
        format!("{sensitivity} · {rate}")
    } else {
        sensitivity
    }
}

pub(crate) fn sensitivity_stages(ui: &mut Ui, reading: &razinux_core::ipc::DpiObservation) {
    paragraph(
        ui,
        "Sensitivity stages",
        FontRole::SectionHeading,
        theme::TEXT,
    );
    let [major, minor] = reading.firmware;
    let [mode, parameter] = reading.mode;
    let summary = format!(
        "Last read · Firmware {major}.{minor} · Mode {mode} (parameter {parameter}) · Raw active field {}",
        reading.bank.active_stage
    );
    paragraph(ui, &summary, FontRole::Hint, theme::MUTED);
    for row in &reading.bank.stages {
        w::key_value(
            ui,
            &format!("ID {}", row.id),
            &format!("X {} DPI · Y {} DPI · Z {}", row.x, row.y, row.z),
        );
    }
}

fn interface(ui: &mut Ui, endpoint: &razinux_core::inventory::HidEndpoint) {
    w::card(ui, |ui| {
        interface_fields(ui, endpoint);
        let (label, kind) = support_label(Support::RecognisedOnly);
        w::badge(ui, label, kind);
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
