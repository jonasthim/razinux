//! Headset pages use capability metadata and the common draft/preview path.
use super::common::*;
use crate::ui::{
    art,
    icons::Icon,
    state::{DeviceSection, sections},
    theme::{self, FontRole, headset as h, metrics as m, mouse as p, shell as s},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{device::*, settings::*};

pub fn show(
    ui: &mut Ui,
    content: Rect,
    data: &PageData<'_>,
    section: DeviceSection,
    state: &mut DevicePageState,
) -> Vec<PageAction> {
    if !data.device.connected && !state.edit_saved {
        return super::device::disconnected(ui, content, data);
    }
    if !matches!(data.settings, DeviceSettings::Headset(_)) {
        return vec![];
    }
    let rect = body_rect(content);
    match section {
        DeviceSection::Overview => overview(ui, rect, data),
        DeviceSection::Lighting => super::lighting::show(ui, rect, data, state),
        DeviceSection::Audio => {
            super::device::not_mapped(ui, rect, data, "Audio", Capability::Audio)
        }
        DeviceSection::Device => super::device::show(ui, rect, data),
        _ => vec![],
    }
}
fn overview(ui: &mut Ui, rect: Rect, data: &PageData<'_>) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("headset-overview", d.id));
    header(ui, rect, id, &d.model, connection(d), !d.connected);
    let (status, kind) = support(d);
    let width = w::galley(ui, status, FontRole::Badge, theme::TEXT).size().x + m::BADGE_PAD_X * 2.;
    w::badge_at(
        ui,
        id.with("support"),
        Pos2::new(rect.right() - width, rect.top() + m::CARD_PADDING),
        status,
        kind,
    );
    let top = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - p::OVERVIEW_RIGHT;
    let stage = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(right - rect.left() - theme::GAP, m::DEVICE_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    art::paint(
        ui,
        id.with("art"),
        Rect::from_center_size(
            stage.center() - Vec2::new(s::ZERO, m::CARD_GAP),
            h::ART_OVERVIEW.into(),
        ),
        d.kind,
        colour(data.settings),
    );
    w::label_center(
        ui,
        id.with("profile"),
        stage.center() + Vec2::new(s::ZERO, h::ART_PROFILE_Y),
        &format!("PROFILE · {}", data.profile),
        FontRole::Caps,
        theme::FAINT,
    );
    let lighting = data.settings.lighting();
    let value: String = match lighting.zones.first() {
        Some(zone)
            if lighting.zones.iter().all(|z| {
                z.effect == zone.effect
                    && z.color == zone.color
                    && z.brightness_pct == zone.brightness_pct
            }) =>
        {
            if zone.effect == Effect::Static
                && zone.color == [theme::TEXT.r(), theme::TEXT.g(), theme::TEXT.b()]
            {
                "Static white".into()
            } else {
                super::home::effect_label(zone.effect).into()
            }
        }
        Some(_) => "Different effects per zone".into(),
        None => "No configured lighting".into(),
    };
    let zone_names = d
        .limits
        .zones
        .iter()
        .map(|z| z.label.as_str())
        .collect::<Vec<_>>()
        .join(" and ");
    let audio_gap = d.gaps.get(&Capability::Audio);
    let cards: [(DeviceSection, Capability, String, String); 2] = [
        (
            DeviceSection::Lighting,
            Capability::Lighting,
            value,
            zone_names,
        ),
        (
            DeviceSection::Audio,
            Capability::Audio,
            audio_gap
                .map_or("Not mapped yet", |g| g.summary.as_str())
                .into(),
            audio_gap
                .map_or("Device-specific audio settings are not mapped yet.", |g| {
                    g.overview_hint.as_str()
                })
                .into(),
        ),
    ];
    let mut actions = vec![];
    let mut y = top;
    for (section, cap, value, sub) in cards {
        if !sections(d).contains(&section) {
            continue;
        }
        let r = Rect::from_min_size(
            Pos2::new(right, y),
            Vec2::new(p::OVERVIEW_RIGHT, p::OVERVIEW_CARD),
        );
        panel(ui, r);
        let response = w::interaction(
            ui,
            Id::unique(("headset-open", d.id, section.label())),
            r,
            section.label(),
            true,
        );
        let pos = r.min + Vec2::new(m::CARD_PADDING, p::CARD_PAD_Y);
        w::label_at(
            ui,
            id.with((section.label(), "cap")),
            pos,
            &if mapped(d, cap) {
                section.label().to_uppercase()
            } else {
                format!("{} · NOT MAPPED YET", section.label().to_uppercase())
            },
            FontRole::Caps,
            if mapped(d, cap) {
                theme::FAINT
            } else {
                theme::CAUTION
            },
        );
        Icon::Right.paint(
            ui,
            Rect::from_min_size(
                Pos2::new(r.right() - m::CARD_PADDING - m::BUTTON_PAD_X, pos.y),
                Vec2::splat(m::BUTTON_PAD_X),
            ),
            theme::FAINT,
        );
        label(
            ui,
            id.with((section.label(), "value")),
            pos + Vec2::new(s::ZERO, p::CARD_VALUE_Y),
            &value,
            FontRole::OverviewValue,
        );
        hint(
            ui,
            id.with((section.label(), "hint")),
            pos + Vec2::new(s::ZERO, p::CARD_HINT_Y),
            &sub,
        );
        if response.clicked() {
            actions.push(PageAction::Open(section));
        }
        y += p::OVERVIEW_CARD + m::CARD_GAP;
    }
    if audio_gap.is_some() && !mapped(d, Capability::Audio) {
        let r = Rect::from_min_size(
            Pos2::new(right, y),
            Vec2::new(p::OVERVIEW_RIGHT, h::HELP_CARD_HEIGHT),
        );
        panel(ui, r);
        w::label_at(
            ui,
            id.with("help-title"),
            r.min + Vec2::new(m::CARD_PADDING, p::CARD_PAD_Y),
            "HELP FINISH THIS HEADSET",
            FontRole::Caps,
            theme::FAINT,
        );
        paragraph(
            ui,
            id.with("help-body"),
            Rect::from_min_max(
                r.min + Vec2::new(m::CARD_PADDING, h::HELP_BODY_Y),
                r.max - Vec2::splat(m::CARD_PADDING),
            ),
            "Verified protocol data is needed to map missing settings. The capture workflow is still being built.",
        );
        let b = Rect::from_min_size(
            Pos2::new(
                r.left() + m::CARD_PADDING,
                r.bottom() - m::CARD_PADDING - theme::CONTROL_HEIGHT,
            ),
            Vec2::new(
                w::button_width(ui, "Start a capture"),
                theme::CONTROL_HEIGHT,
            ),
        );
        if w::button(
            ui,
            id.with("capture"),
            b,
            "Start a capture",
            w::ButtonKind::Normal,
            true,
        )
        .clicked()
        {
            actions.push(PageAction::Capture);
        }
    }
    actions
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SavedAudioPage {
    #[default]
    Playback,
    Microphone,
    Spatial,
    LivePlayback,
}

pub(crate) struct SavedAudioOptions {
    pub interactive: bool,
    pub live_playback: bool,
}

/// Saved playback EQ uses the measured preset banks without attaching a hardware target.
pub(crate) fn show_saved_audio(
    ui: &mut Ui,
    content: Rect,
    profile: razinux_core::ProfileId,
    device: DeviceId,
    headset: &mut razinux_core::workspace::ImportedHeadsetProfile,
    page: &mut SavedAudioPage,
    options: SavedAudioOptions,
) {
    let interactive = options.interactive;
    let mut choices = Vec::new();
    if headset.playback_equalizer.is_some()
        || headset.playback_enhancements.is_some()
        || headset.game_chat_balance.is_some()
    {
        choices.push((SavedAudioPage::Playback, "Playback"));
    }
    if headset.microphone.is_some() || headset.microphone_equalizer.is_some() {
        choices.push((SavedAudioPage::Microphone, "Microphone"));
    }
    if headset.spatial_audio.is_some() || headset.model.supports_saved_center_focus() {
        choices.push((SavedAudioPage::Spatial, "Spatial"));
    }
    if options.live_playback && headset.model.playback_usb_product_id().is_some() {
        choices.push((SavedAudioPage::LivePlayback, "Playback device"));
    }
    if !choices.iter().any(|(choice, _)| choice == page) {
        let Some((first, _)) = choices.first() else {
            return;
        };
        *page = *first;
    }
    let rect = body_rect(content);
    let id = Id::unique(("saved-headset-audio", profile, device));
    header(
        ui,
        rect,
        id,
        "Audio",
        match page {
            SavedAudioPage::Playback => "Editing saved playback settings.",
            SavedAudioPage::Microphone => "Editing saved microphone settings.",
            SavedAudioPage::Spatial => "Editing saved spatial audio settings.",
            SavedAudioPage::LivePlayback => "Apply saved stereo playback settings.",
        },
        false,
    );
    if choices.len() > 1 {
        let labels: Vec<_> = choices.iter().map(|(_, label)| *label).collect();
        let width = w::segmented_width(ui, &labels);
        let bounds = Rect::from_min_size(
            Pos2::new(rect.right() - width, rect.top()),
            Vec2::new(width, p::HEADER_HEIGHT),
        );
        scope(ui, bounds, id.with("audio-page"), |ui| {
            w::segmented(ui, id.with("audio-page-selector"), page, &choices);
        });
    }
    if *page == SavedAudioPage::LivePlayback {
        return;
    }
    if *page == SavedAudioPage::Spatial {
        let mut top = rect.top() + p::HEADER_HEIGHT;
        if let Some(mut enabled) = headset.spatial_audio {
            let card = Rect::from_min_size(
                Pos2::new(rect.left(), top),
                Vec2::new(rect.width(), h::BALANCE_CARD_HEIGHT),
            );
            panel(ui, card);
            scope(
                ui,
                card.shrink(m::CARD_PADDING),
                id.with("spatial-audio"),
                |ui| {
                    ui.label(
                        egui::RichText::new("Spatial audio").font(FontRole::SectionHeading.id()),
                    );
                    ui.add_enabled_ui(interactive, |ui| {
                        if w::toggle(
                            ui,
                            id.with("spatial-enabled"),
                            "Spatial audio",
                            &mut enabled,
                        )
                        .changed()
                        {
                            headset.set_spatial_audio(enabled);
                        }
                    });
                    ui.label(
                        egui::RichText::new(
                            "Saved profile setting. Physical audio application is pending.",
                        )
                        .font(FontRole::Hint.id())
                        .color(theme::MUTED),
                    );
                },
            );
            top = card.bottom() + m::CARD_GAP;
        }
        if headset.model.supports_saved_center_focus() {
            let card = Rect::from_min_size(
                Pos2::new(rect.left(), top),
                Vec2::new(rect.width(), h::BALANCE_CARD_HEIGHT),
            );
            panel(ui, card);
            let mut enabled = headset.center_focus_enabled();
            scope(
                ui,
                card.shrink(m::CARD_PADDING),
                id.with("center-focus"),
                |ui| {
                    ui.label(
                        egui::RichText::new("Centre focus").font(FontRole::SectionHeading.id()),
                    );
                    ui.add_enabled_ui(interactive, |ui| {
                        if w::toggle(
                            ui,
                            id.with("center-focus-enabled"),
                            "Centre focus",
                            &mut enabled,
                        )
                        .changed()
                        {
                            headset.set_center_focus(enabled);
                        }
                    });
                    ui.label(
                        egui::RichText::new(
                            "Saved profile setting. Physical audio application is pending.",
                        )
                        .font(FontRole::Hint.id())
                        .color(theme::MUTED),
                    );
                },
            );
        }
        return;
    }
    if *page == SavedAudioPage::Microphone {
        let mut top = rect.top() + p::HEADER_HEIGHT;
        if let Some(settings) = headset.microphone.as_mut() {
            let card = Rect::from_min_size(
                Pos2::new(rect.left(), top),
                Vec2::new(rect.width(), h::MICROPHONE_CARD_HEIGHT),
            );
            show_saved_microphone(
                ui,
                card,
                id.with("microphone"),
                headset.model,
                settings,
                interactive,
            );
            top = card.bottom() + m::CARD_GAP;
        }
        if let Some(equalizer) = headset.microphone_equalizer.as_mut() {
            let card = Rect::from_min_size(
                Pos2::new(rect.left(), top),
                Vec2::new(rect.width(), h::MICROPHONE_EQ_CARD_HEIGHT),
            );
            show_saved_microphone_equalizer(
                ui,
                card,
                id.with("microphone-eq"),
                headset.model,
                equalizer,
                interactive,
            );
        }
        return;
    }
    let mut top = rect.top() + p::HEADER_HEIGHT;
    if let Some(equalizer) = headset.playback_equalizer.as_mut() {
        let card = Rect::from_min_size(
            Pos2::new(rect.left(), top),
            Vec2::new(rect.width(), h::EQ_CARD_HEIGHT),
        );
        show_saved_playback_equalizer(ui, card, id, headset.model, equalizer, interactive);
        top = card.bottom() + m::CARD_GAP;
    }
    if let Some(settings) = headset.playback_enhancements.as_mut() {
        let enhancements = Rect::from_min_size(
            Pos2::new(rect.left(), top),
            Vec2::new(rect.width(), h::ENHANCEMENT_CARD_HEIGHT),
        );
        show_saved_enhancements(
            ui,
            enhancements,
            id.with("playback-enhancements"),
            headset.model,
            settings,
            interactive,
        );
        top = enhancements.bottom() + m::CARD_GAP;
    }
    if let (Some(setting), Some(range)) = (headset.subwoofer, headset.model.subwoofer_level_range())
    {
        let card = Rect::from_min_size(
            Pos2::new(rect.left(), top),
            Vec2::new(rect.width(), h::BALANCE_CARD_HEIGHT),
        );
        panel(ui, card);
        scope(
            ui,
            card.shrink(m::CARD_PADDING),
            id.with("subwoofer"),
            |ui| {
                ui.label(egui::RichText::new("Subwoofer").font(FontRole::SectionHeading.id()));
                ui.add_enabled_ui(interactive, |ui| {
                    let mut level = setting.level;
                    let width = ui.available_width();
                    if w::slider_number(
                        ui,
                        id.with("subwoofer-level"),
                        "Subwoofer level",
                        &mut level,
                        range,
                        "",
                        w::SliderNumberWidth {
                            total: width,
                            number: p::VALUE_WIDTH,
                        },
                    )
                    .changed()
                    {
                        headset.set_subwoofer_level(level);
                    }
                });
            },
        );
        top = card.bottom() + m::CARD_GAP;
    }
    if let Some(balance) = headset.game_chat_balance.as_mut() {
        let card = Rect::from_min_size(
            Pos2::new(rect.left(), top),
            Vec2::new(rect.width(), h::BALANCE_CARD_HEIGHT),
        );
        panel(ui, card);
        scope(
            ui,
            card.shrink(m::CARD_PADDING),
            id.with("game-chat-balance"),
            |ui| {
                use razinux_core::workspace::HEADSET_GAME_CHAT_BALANCE;
                ui.label(
                    egui::RichText::new("Game/chat balance").font(FontRole::SectionHeading.id()),
                );
                ui.add_enabled_ui(interactive, |ui| {
                    let width = ui.available_width();
                    w::slider_number(
                        ui,
                        id.with("balance"),
                        "Game/chat balance",
                        balance,
                        HEADSET_GAME_CHAT_BALANCE,
                        "",
                        w::SliderNumberWidth {
                            total: width,
                            number: p::VALUE_WIDTH,
                        },
                    );
                    ui.horizontal(|ui| {
                        ui.label("Game");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label("Chat");
                        });
                    });
                });
            },
        );
    }
}

pub(crate) fn show_live_playback(
    ui: &mut Ui,
    content: Rect,
    control: &mut crate::native_playback::Control,
    config: &crate::workspace_connection::ServiceConfig,
    saved: &razinux_core::workspace::ImportedHeadsetProfile,
    interactive: bool,
    dirty: bool,
) {
    use crate::native_playback::{PlaybackIntent, PlaybackKind};
    use razinux_core::ipc::EqualizerRoutePhase;
    let Some(kind) = PlaybackKind::from_model(saved.model) else {
        return;
    };
    let Some(product_id) = saved.model.playback_usb_product_id() else {
        return;
    };
    control.refresh(config, ui.ctx());
    let choices = control.targets(product_id);
    let intent = PlaybackIntent::from_profile(saved, kind);
    let rect = body_rect(content);
    let card = Rect::from_min_size(
        Pos2::new(rect.left(), rect.top() + p::HEADER_HEIGHT),
        Vec2::new(rect.width(), h::EQ_CARD_HEIGHT),
    );
    let id = Id::unique("live-playback-device");
    panel(ui, card);
    scope(ui, card.shrink(m::CARD_PADDING), id, |ui| {
        ui.label(
            egui::RichText::new(match kind {
                PlaybackKind::Leviathan => "Stereo playback",
                PlaybackKind::BlackShark => "Playback equaliser",
            })
            .font(FontRole::SectionHeading.id()),
        );
        let hint = |ui: &mut Ui, message: &str| {
            ui.label(
                egui::RichText::new(message)
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
        };
        hint(
            ui,
            match kind {
                PlaybackKind::Leviathan => {
                    "48 kHz stereo equaliser and centre focus through PipeWire."
                }
                PlaybackKind::BlackShark => "48 kHz stereo software equaliser through PipeWire.",
            },
        );
        ui.add_space(m::CARD_GAP);
        ui.label(egui::RichText::new("Playback device").font(FontRole::BodyStrong.id()));
        if choices.is_empty() {
            hint(
                ui,
                control.observation_error().unwrap_or(if control.gear_parent_selected() {
                    match kind { PlaybackKind::Leviathan => "Waiting for the selected USB speaker. Return to Gear to choose another connection.", PlaybackKind::BlackShark => "Waiting for the selected USB headset. Return to Gear to choose another connection." }
                } else {
                    match kind { PlaybackKind::Leviathan => "Waiting for a matching connected stereo speaker.", PlaybackKind::BlackShark => "Waiting for a matching connected stereo headset." }
                }),
            );
        } else {
            let options: Vec<_> = choices
                .iter()
                .map(|(target, label)| (Some(target.clone()), label.as_str()))
                .collect();
            ui.add_enabled_ui(interactive && !control.busy(), |ui| {
                w::dropdown(
                    ui,
                    id.with("target"),
                    "Playback device",
                    &mut control.selected,
                    &options,
                    ui.available_width(),
                );
            });
        }
        ui.add_space(m::CARD_GAP);
        ui.label(egui::RichText::new(kind.reference_label()).font(FontRole::BodyStrong.id()));
        let reference = match control.reference(kind) {
            Some(Ok(true)) => "Verified reference available",
            Some(Ok(false)) => kind.choose_message(),
            Some(Err(message)) => message,
            None => match kind {
                PlaybackKind::Leviathan => "Checking speaker reference…",
                PlaybackKind::BlackShark => "Checking headphone reference…",
            },
        };
        hint(ui, reference);
        let import_enabled = interactive && !control.busy();
        if live_button(
            ui,
            id,
            kind.import_label(),
            w::ButtonKind::Normal,
            import_enabled,
        ) {
            control.browse(config, kind);
        }
        ui.add_space(m::CARD_GAP);
        if kind == PlaybackKind::BlackShark {
            hint(
                ui,
                if saved.model == razinux_core::workspace::SavedHeadsetModel::BlackSharkV2Pro2023 {
                    "Applies the saved software curve. Firmware presets and playback enhancements require further mapping."
                } else {
                    "Applies the saved software curve. Playback enhancements require further mapping."
                },
            );
        }
        let route = control.selected_route().map(|route| match &route.phase {
            EqualizerRoutePhase::Starting => "Starting playback processing",
            EqualizerRoutePhase::FilterLoaded => "Playback filter loaded",
            EqualizerRoutePhase::Stopping => "Stopping playback processing",
            EqualizerRoutePhase::Stopped => "Playback processing stopped",
            EqualizerRoutePhase::Failed { message } => message,
        });
        if let Some(route) = route {
            hint(ui, route);
        } else if control.route_active() {
            hint(ui, "Another playback route is active.");
        } else if let Some(error) = control.route_error() {
            hint(ui, error);
        }
        if dirty {
            hint(ui, "Save to profile before applying playback.");
        } else if let Err(error) = &intent {
            hint(ui, &error.to_string());
        }
        ui.horizontal(|ui| {
            let can_apply = interactive
                && !dirty
                && intent
                    .as_ref()
                    .is_ok_and(|intent| control.can_apply(*intent));
            if live_button(ui, id, "Apply to device", w::ButtonKind::Primary, can_apply)
                && let Ok(intent) = intent
            {
                control.apply(config, intent);
            }
            if live_button(
                ui,
                id,
                "Stop processing",
                w::ButtonKind::Normal,
                interactive && control.can_stop(),
            ) {
                control.stop(config);
            }
        });
        if let Some(activity) = control.activity() {
            hint(ui, activity);
        } else if let Some(message) = &control.message {
            let (message, colour) = match message {
                Ok(message) => (message.as_str(), theme::MUTED),
                Err(message) => (message.as_str(), theme::DANGER),
            };
            ui.label(
                egui::RichText::new(message)
                    .font(FontRole::Hint.id())
                    .color(colour),
            );
        }
    });
}

fn live_button(ui: &mut Ui, id: Id, label: &str, kind: w::ButtonKind, enabled: bool) -> bool {
    let rect = ui
        .allocate_exact_size(
            Vec2::new(w::button_width(ui, label), theme::CONTROL_HEIGHT),
            egui::Sense::hover(),
        )
        .0;
    w::button(ui, id.with(label), rect, label, kind, enabled).clicked()
}

fn show_saved_playback_equalizer(
    ui: &mut Ui,
    card: Rect,
    id: Id,
    model: razinux_core::workspace::SavedHeadsetModel,
    equalizer: &mut razinux_core::workspace::SavedHeadsetEqualizer,
    interactive: bool,
) {
    use razinux_core::workspace::SavedHeadsetEqMode;
    panel(ui, card);
    let inner = card.shrink(m::CARD_PADDING);
    let interactive = interactive && equalizer.can_edit_playback(model);
    scope(ui, inner, id.with("controls"), |ui| {
        ui.add_enabled_ui(interactive, |ui| {
            ui.label(egui::RichText::new("Playback equaliser").font(FontRole::SectionHeading.id()));
            if equalizer.esports.is_some() && !model.uses_compact_playback_equalizer() {
                let mut mode = equalizer.selected_mode;
                if w::segmented(
                    ui,
                    id.with("mode"),
                    &mut mode,
                    &[
                        (SavedHeadsetEqMode::Standard, "Standard"),
                        (SavedHeadsetEqMode::Esports, "Esports"),
                    ],
                )
                .changed()
                {
                    equalizer.select_mode(model, mode);
                }
            }
            if let Some(bank) = equalizer.selected_bank() {
                let mut selected = bank.selected.clone();
                let choices: Vec<_> = bank
                    .presets
                    .iter()
                    .map(|preset| (preset.name.clone(), preset.label()))
                    .collect();
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label("Preset");
                    ui.add_space(m::CARD_GAP);
                    changed = w::dropdown(
                        ui,
                        id.with("preset"),
                        "Preset",
                        &mut selected,
                        &choices,
                        p::OVERVIEW_RIGHT,
                    )
                    .changed();
                });
                if changed {
                    equalizer.select_preset(model, &selected);
                }
            }
            let Some(preset) = equalizer.selected_preset() else {
                return;
            };
            let mut gains = preset.current_db;
            let defaults = preset.default_db;
            ui.add_space(m::CARD_GAP);
            saved_equalizer_bands(ui, id, &mut gains, model.playback_eq_gain_db());
            if gains != preset.current_db {
                equalizer.set_current_gains(model, gains);
            }
            ui.add_space(m::CARD_GAP);
            ui.horizontal(|ui| {
                for (index, (text, enabled)) in [
                    (
                        "Restore defaults",
                        gains != defaults && equalizer.can_restore_selected_defaults(model),
                    ),
                    ("Flatten", gains != [0; 10]),
                ]
                .into_iter()
                .enumerate()
                {
                    if index != 0 {
                        ui.add_space(m::CARD_GAP);
                    }
                    let button = ui
                        .allocate_exact_size(
                            Vec2::new(w::button_width(ui, text), theme::CONTROL_HEIGHT),
                            egui::Sense::hover(),
                        )
                        .0;
                    if w::button(
                        ui,
                        id.with(text),
                        button,
                        text,
                        w::ButtonKind::Normal,
                        enabled && interactive,
                    )
                    .clicked()
                    {
                        if text == "Restore defaults" {
                            equalizer.restore_selected_defaults(model);
                        } else {
                            equalizer.set_current_gains(model, [0; 10]);
                        }
                    }
                }
            });
        });
        ui.add_space(m::CARD_GAP);
        ui.label(
            egui::RichText::new("Not assigned · Save to profile stores these settings.")
                .font(FontRole::Hint.id())
                .color(theme::MUTED),
        );
    });
}

fn show_saved_enhancements(
    ui: &mut Ui,
    card: Rect,
    id: Id,
    model: razinux_core::workspace::SavedHeadsetModel,
    settings: &mut razinux_core::workspace::SavedHeadsetEnhancements,
    interactive: bool,
) {
    use razinux_core::workspace::{HEADSET_ENHANCEMENT_LEVEL, SavedPlaybackEnhancement};
    panel(ui, card);
    scope(ui, card.shrink(m::CARD_PADDING), id, |ui| {
        ui.label(egui::RichText::new("Playback enhancements").font(FontRole::SectionHeading.id()));
        if model.enhancements_exclusive() {
            ui.label(
                egui::RichText::new("One enhancement at a time.")
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
        }
        ui.add_enabled_ui(interactive, |ui| {
            ui.columns(SavedPlaybackEnhancement::ALL.len(), |columns| {
                for (column, effect) in columns.iter_mut().zip(SavedPlaybackEnhancement::ALL) {
                    let label = effect.label();
                    let mut enabled = settings.setting(effect).enabled;
                    if w::toggle(column, id.with((label, "enabled")), label, &mut enabled).changed()
                    {
                        settings.set_enabled(model, effect, enabled);
                    }
                    let setting = settings.setting(effect);
                    let mut level = setting.level;
                    column.add_enabled_ui(setting.enabled, |ui| {
                        let width = ui.available_width();
                        if w::slider_number(
                            ui,
                            id.with((label, "level")),
                            label,
                            &mut level,
                            HEADSET_ENHANCEMENT_LEVEL,
                            "",
                            w::SliderNumberWidth {
                                total: width,
                                number: p::VALUE_WIDTH,
                            },
                        )
                        .changed()
                        {
                            settings.set_level(effect, level);
                        }
                    });
                }
            });
        });
    });
}

fn show_saved_microphone(
    ui: &mut Ui,
    card: Rect,
    id: Id,
    model: razinux_core::workspace::SavedHeadsetModel,
    settings: &mut razinux_core::workspace::SavedMicrophoneSettings,
    interactive: bool,
) {
    use razinux_core::workspace::SavedMicrophoneControl;
    panel(ui, card);
    scope(ui, card.shrink(m::CARD_PADDING), id, |ui| {
        ui.label(egui::RichText::new("Microphone").font(FontRole::SectionHeading.id()));
        if model.microphone_enhancements_exclusive() {
            ui.label(
                egui::RichText::new("One enhancement at a time.")
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
        }
        ui.add_enabled_ui(interactive, |ui| {
            for row in SavedMicrophoneControl::choices(model).chunks(2) {
                ui.add_space(m::CARD_GAP);
                ui.columns(2, |columns| {
                    for (column, &control) in columns.iter_mut().zip(row) {
                        let label = control.label();
                        let Some(setting) = settings.setting(control) else {
                            continue;
                        };
                        let mut enabled = setting.enabled;
                        let control_editable = settings.control_editable(control);
                        if column
                            .add_enabled_ui(control_editable, |ui| {
                                w::toggle(ui, id.with((label, "enabled")), label, &mut enabled)
                            })
                            .inner
                            .changed()
                        {
                            settings.set_enabled(model, control, enabled);
                        }
                        let Some(setting) = settings.setting(control) else {
                            continue;
                        };
                        let mut level = setting.level;
                        column.add_enabled_ui(control_editable && setting.enabled, |ui| {
                            let width = ui.available_width();
                            let changed = if control == SavedMicrophoneControl::NoiseReduction
                                && model.microphone_noise_reduction_has_discrete_levels()
                            {
                                w::dropdown(
                                    ui,
                                    id.with((label, "level")),
                                    label,
                                    &mut level,
                                    &[(50, "Low"), (100, "High")],
                                    width,
                                )
                                .changed()
                            } else {
                                w::slider_number(
                                    ui,
                                    id.with((label, "level")),
                                    label,
                                    &mut level,
                                    control.range(model),
                                    "",
                                    w::SliderNumberWidth {
                                        total: width,
                                        number: p::VALUE_WIDTH,
                                    },
                                )
                                .changed()
                            };
                            if changed {
                                settings.set_level(model, control, level);
                            }
                        });
                    }
                });
            }
        });
        ui.add_space(m::CARD_GAP);
        ui.label(
            egui::RichText::new("Not assigned · Save to profile stores these settings.")
                .font(FontRole::Hint.id())
                .color(theme::MUTED),
        );
    });
}

fn saved_equalizer_bands(
    ui: &mut Ui,
    id: Id,
    gains: &mut [i8; 10],
    range: std::ops::RangeInclusive<i8>,
) {
    use razinux_core::workspace::HEADSET_EQ_FREQUENCIES_HZ;
    ui.columns(2, |columns| {
        for (column, band_group) in columns.iter_mut().zip([0..5, 5..10]) {
            for band in band_group {
                let frequency = format!("{} Hz", HEADSET_EQ_FREQUENCIES_HZ[band]);
                column.horizontal(|ui| {
                    let name_rect = ui
                        .allocate_exact_size(
                            Vec2::new(p::VALUE_WIDTH, theme::CONTROL_HEIGHT),
                            egui::Sense::hover(),
                        )
                        .0;
                    w::label_at(
                        ui,
                        id.with((band, "label")),
                        name_rect.left_top(),
                        &frequency,
                        FontRole::Body,
                        theme::TEXT,
                    );
                    let width =
                        (ui.available_width() - p::VALUE_WIDTH - m::CARD_GAP).max(m::SLIDER_THUMB);
                    w::signed_slider(
                        ui,
                        id.with((band, "slider")),
                        &frequency,
                        &mut gains[band],
                        range.clone(),
                        width,
                    );
                    w::signed_number_field(
                        ui,
                        id.with((band, "value")),
                        &frequency,
                        &mut gains[band],
                        range.clone(),
                        "dB",
                        p::VALUE_WIDTH,
                    );
                });
            }
        }
    });
}

fn show_saved_microphone_equalizer(
    ui: &mut Ui,
    card: Rect,
    id: Id,
    model: razinux_core::workspace::SavedHeadsetModel,
    equalizer: &mut razinux_core::workspace::SavedMicrophoneEqualizer,
    interactive: bool,
) {
    use razinux_core::workspace::{SavedHeadsetModel, SavedMicrophoneEqMode};
    panel(ui, card);
    scope(ui, card.shrink(m::CARD_PADDING), id, |ui| {
        ui.label(egui::RichText::new("Microphone equaliser").font(FontRole::SectionHeading.id()));
        ui.add_enabled_ui(interactive, |ui| {
            let choices: Vec<_> = SavedMicrophoneEqMode::choices(model)
                .iter()
                .map(|mode| (*mode, mode.label()))
                .collect();
            let mut selected = equalizer.selected_mode;
            ui.horizontal(|ui| {
                ui.label("Preset");
                ui.add_space(m::CARD_GAP);
                if w::dropdown(
                    ui,
                    id.with("preset"),
                    "Preset",
                    &mut selected,
                    &choices,
                    p::OVERVIEW_RIGHT,
                )
                .changed()
                {
                    equalizer.select_mode(model, selected);
                }
            });
            ui.add_space(m::CARD_GAP);
            let Some(mut gains) = equalizer.gains(model) else {
                return;
            };
            let writable = model != SavedHeadsetModel::KrakenV4;
            ui.add_enabled_ui(writable, |ui| {
                saved_equalizer_bands(ui, id, &mut gains, model.microphone_eq_gain_db())
            });
            if Some(gains) != equalizer.gains(model) {
                equalizer.set_gains(model, gains);
            }
            if writable {
                ui.add_space(m::CARD_GAP);
                let label = "Reset";
                let button = ui
                    .allocate_exact_size(
                        Vec2::new(w::button_width(ui, label), theme::CONTROL_HEIGHT),
                        egui::Sense::hover(),
                    )
                    .0;
                if w::button(
                    ui,
                    id.with("reset"),
                    button,
                    label,
                    w::ButtonKind::Normal,
                    interactive,
                )
                .clicked()
                {
                    equalizer.reset(model);
                }
            }
        });
    });
}
