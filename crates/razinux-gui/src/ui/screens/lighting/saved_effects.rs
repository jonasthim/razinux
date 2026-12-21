use super::{hint, labelled_colour_field, p, rgb_hex, theme, w};
use eframe::egui::{self, Id, Ui, Vec2};
use razinux_core::{
    settings::Rgb,
    workspace::{
        SavedAmbientScreen, SavedAudioGain, SavedCynosaColour, SavedCynosaEffectMode,
        SavedEffectColor, SavedEffectLimits, SavedLightingEffect as Effect,
        SavedLightingEffectKind as Kind, SavedMatEffect, SavedReactiveDuration,
        SavedTidalDirection, SavedWheelDirection,
    },
};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct SavedEffectControls {
    held: BTreeMap<Kind, Effect>,
    colour: [ColourInput; 2],
}

impl SavedEffectControls {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        id: Id,
        effect: &mut Effect,
        limits: SavedEffectLimits,
    ) {
        if let Some(kind) = Self::effect_tiles(ui, id, effect.kind(), limits)
            && effect.kind() != kind
        {
            self.select(effect, kind, limits);
        }
        self.show_fields(ui, id, effect, limits);
    }

    pub(super) fn show_mat(
        &mut self,
        ui: &mut Ui,
        id: Id,
        selection: &mut SavedMatEffect,
        limits: SavedEffectLimits,
    ) {
        let kind = match *selection {
            SavedMatEffect::Configured(effect) => effect.kind(),
            SavedMatEffect::UnconfiguredWave => Kind::Wave,
        };
        if let Some(selected) = Self::effect_tiles(ui, id, kind, limits) {
            match selection {
                SavedMatEffect::Configured(effect) if selected != kind => {
                    self.select(effect, selected, limits)
                }
                SavedMatEffect::UnconfiguredWave => {
                    *selection = SavedMatEffect::Configured(limits.default_effect(selected));
                }
                _ => {}
            }
        }
        match selection {
            SavedMatEffect::Configured(effect) => self.show_fields(ui, id, effect, limits),
            SavedMatEffect::UnconfiguredWave => {
                ui.label(
                    egui::RichText::new(
                        "Direction unspecified. Select Wave to choose a direction.",
                    )
                    .font(theme::FontRole::Hint.id())
                    .color(theme::MUTED),
                );
            }
        }
    }

    fn effect_tiles(ui: &mut Ui, id: Id, active: Kind, limits: SavedEffectLimits) -> Option<Kind> {
        field_label(ui, id, "Effect");
        let gap = p::LIGHTING_EFFECT_GAP;
        let width = (ui.available_width() - gap * 2.) / 3.;
        let mut selected = None;
        for row in limits.kinds.chunks(3) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &kind in row {
                    if w::effect_tile(ui, id.with(kind), kind.label(), active == kind, width)
                        .clicked()
                    {
                        selected = Some(kind);
                    }
                }
            });
            ui.add_space(gap);
        }
        ui.add_space(theme::GAP);
        selected
    }

    pub(crate) fn show_dropdown(
        &mut self,
        ui: &mut Ui,
        id: Id,
        effect: &mut Effect,
        limits: SavedEffectLimits,
    ) {
        if let Effect::CynosaPro {
            active,
            static_colour,
            breathing_colour,
        } = effect
        {
            show_cynosa_pro(ui, id, active, static_colour, breathing_colour);
            return;
        }
        field_label(ui, id, "Effect");
        let choices: Vec<_> = limits
            .kinds
            .iter()
            .map(|kind| (*kind, kind.label()))
            .collect();
        let mut selected = effect.kind();
        if w::dropdown(
            ui,
            id.with("effect"),
            "Effect",
            &mut selected,
            &choices,
            ui.available_width(),
        )
        .changed()
        {
            self.select(effect, selected, limits);
        }
        ui.add_space(theme::GAP);
        self.show_fields(ui, id, effect, limits);
    }

    pub(crate) fn show_optional_dropdown(
        &mut self,
        ui: &mut Ui,
        id: Id,
        effect: &mut Option<Effect>,
        limits: SavedEffectLimits,
    ) {
        if let Some(current) = effect {
            self.show_dropdown(ui, id, current, limits);
            return;
        }
        field_label(ui, id, "Effect");
        let choices: Vec<_> = limits
            .kinds
            .iter()
            .map(|kind| (Some(*kind), kind.label()))
            .collect();
        let mut selected = None;
        if w::dropdown(
            ui,
            id.with("effect"),
            "Effect",
            &mut selected,
            &choices,
            ui.available_width(),
        )
        .changed()
            && let Some(kind) = selected
        {
            *effect = Some(limits.default_effect(kind));
            self.colour = Default::default();
        }
        ui.add_space(theme::GAP);
    }

    fn select(&mut self, effect: &mut Effect, kind: Kind, limits: SavedEffectLimits) {
        self.held.insert(effect.kind(), *effect);
        *effect = self
            .held
            .get(&kind)
            .copied()
            .filter(|held| limits.permits(*held))
            .unwrap_or_else(|| limits.default_effect(kind));
        self.colour = Default::default();
    }

    fn show_fields(&mut self, ui: &mut Ui, id: Id, effect: &mut Effect, limits: SavedEffectLimits) {
        if !limits.fixed_defaults.is_empty() {
            return;
        }
        let id = id.with(effect.kind());
        match effect {
            Effect::CynosaPro {
                active,
                static_colour,
                breathing_colour,
            } => show_cynosa_pro(ui, id, active, static_colour, breathing_colour),
            Effect::Static { color } | Effect::Ripple { color } => {
                self.colour[0].show_rgb(ui, id, color)
            }
            Effect::Radiate { color, gradient } => {
                w::toggle(ui, id.with("gradient"), "Gradient pattern", gradient);
                ui.add_space(theme::GAP);
                ui.add_enabled_ui(!*gradient, |ui| self.colour[0].show_rgb(ui, id, color));
            }
            Effect::Ambient { screen } => {
                field_label(ui, id, "Screen area");
                w::dropdown(
                    ui,
                    id.with("screen"),
                    "Screen area",
                    screen,
                    &SavedAmbientScreen::CHOICES,
                    ui.available_width(),
                );
            }
            Effect::Wheel { direction } => {
                field_label(ui, id, "Direction");
                w::segmented(
                    ui,
                    id.with("direction"),
                    direction,
                    &[
                        (SavedWheelDirection::Clockwise, "Clockwise"),
                        (SavedWheelDirection::Anticlockwise, "Anticlockwise"),
                    ],
                );
            }
            Effect::Breathing {
                first,
                second,
                random,
            } => {
                w::toggle(ui, id.with("random"), "Random colours", random);
                ui.add_space(theme::GAP);
                self.show_pair(ui, id, first, second, *random);
            }
            Effect::Spectrum | Effect::Fire => {}
            Effect::Starlight {
                first,
                second,
                random,
                duration,
            } => {
                w::toggle(ui, id.with("random"), "Random colours", random);
                ui.add_space(theme::GAP);
                self.show_pair(ui, id, first, second, *random);
                ui.add_space(theme::GAP);
                field_label(ui, id, "Duration");
                w::segmented(
                    ui,
                    id.with("duration"),
                    duration,
                    &[
                        (SavedReactiveDuration::Short, "Short"),
                        (SavedReactiveDuration::Medium, "Medium"),
                        (SavedReactiveDuration::Long, "Long"),
                    ],
                );
            }
            Effect::Wave { direction } => {
                field_label(ui, id, "Direction");
                w::segmented(
                    ui,
                    id.with("direction"),
                    direction,
                    &limits
                        .wave_directions
                        .iter()
                        .map(|direction| (*direction, direction.label()))
                        .collect::<Vec<_>>(),
                );
            }
            Effect::Reactive { color, duration } => {
                self.colour[0].show_rgb(ui, id, color);
                ui.add_space(theme::GAP);
                field_label(ui, id, "Duration");
                w::segmented(
                    ui,
                    id.with("duration"),
                    duration,
                    &[
                        (SavedReactiveDuration::Short, "Short"),
                        (SavedReactiveDuration::Medium, "Medium"),
                        (SavedReactiveDuration::Long, "Long"),
                    ],
                );
            }
            Effect::Audio { color, gain } => {
                field_label(ui, id, "Gain");
                let levels: Vec<_> = SavedAudioGain::choices()
                    .map(|level| (level, format!("{}×", level.multiplier())))
                    .collect();
                let choices: Vec<_> = levels
                    .iter()
                    .map(|(level, name)| (*level, name.as_str()))
                    .collect();
                if w::dropdown(ui, id.with("gain"), "Gain", gain, &choices, p::HEX_WIDTH).changed()
                {
                    *color = None;
                }
            }
            Effect::Tidal {
                first,
                second,
                random,
                direction,
            } => {
                field_label(ui, id, "Direction");
                w::segmented(
                    ui,
                    id.with("direction"),
                    direction,
                    &[
                        (SavedTidalDirection::In, "Inward"),
                        (SavedTidalDirection::Out, "Outward"),
                    ],
                );
                ui.add_space(theme::GAP);
                w::toggle(ui, id.with("random"), "Random colours", random);
                ui.add_space(theme::GAP);
                self.show_pair(ui, id, first, second, *random);
            }
        }
    }

    fn show_pair(
        &mut self,
        ui: &mut Ui,
        id: Id,
        first: &mut SavedEffectColor,
        second: &mut SavedEffectColor,
        random: bool,
    ) {
        ui.add_enabled_ui(!random, |ui| {
            self.colour[0].show_optional(ui, id.with("first"), "Colour 1", first);
            ui.add_space(theme::GAP);
            self.colour[1].show_optional(ui, id.with("second"), "Colour 2", second);
        });
    }
}

#[derive(Default)]
struct ColourInput {
    value: Option<Rgb>,
    hex: String,
}

impl ColourInput {
    fn show(&mut self, ui: &mut Ui, id: Id, label: &str, value: Option<Rgb>) -> Option<Rgb> {
        if self.value != value {
            self.value = value;
            self.hex = value.map_or_else(String::new, rgb_hex);
        }
        let height = p::LIGHTING_HEX_Y - p::LIGHTING_COLOUR_Y + theme::CONTROL_HEIGHT;
        let (bounds, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), height),
            egui::Sense::hover(),
        );
        if labelled_colour_field(ui, id, bounds.min, label, value, &mut self.hex) {
            let selected = w::parse_hex_rgb(&self.hex)?;
            self.value = Some(selected);
            Some(selected)
        } else {
            None
        }
    }

    fn show_rgb(&mut self, ui: &mut Ui, id: Id, value: &mut Rgb) {
        if let Some(colour) = self.show(ui, id, "Colour", Some(*value)) {
            *value = colour;
        }
    }

    fn show_optional(&mut self, ui: &mut Ui, id: Id, label: &str, value: &mut SavedEffectColor) {
        if let Some(colour) = self.show(ui, id, label, rgb(*value)) {
            *value = SavedEffectColor::Rgb(colour);
        }
        ui.add_space(p::LIGHTING_EFFECT_GAP);
        let (button, _) = ui.allocate_exact_size(
            Vec2::new(w::button_width(ui, "No colour"), theme::CONTROL_HEIGHT),
            egui::Sense::hover(),
        );
        let response = w::button(
            ui,
            id.with("blank"),
            button,
            "No colour",
            w::ButtonKind::Normal,
            *value != SavedEffectColor::Blank,
        )
        .on_hover_text(format!("{label} · No colour"));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_label(format!("{label} · No colour"));
        });
        if response.clicked() {
            *value = SavedEffectColor::Blank;
        }
    }
}

fn show_cynosa_pro(
    ui: &mut Ui,
    id: Id,
    active: &mut SavedCynosaEffectMode,
    static_colour: &mut SavedCynosaColour,
    breathing_colour: &mut SavedCynosaColour,
) {
    field_label(ui, id, "Effect");
    w::segmented(
        ui,
        id.with("active"),
        active,
        &SavedCynosaEffectMode::CHOICES,
    );
    ui.add_space(theme::GAP);
    ui.columns(2, |columns| {
        let static_column = &mut columns[0];
        field_label(static_column, id, "Static colour");
        static_column.add_enabled_ui(*active == SavedCynosaEffectMode::Static, |ui| {
            w::dropdown(
                ui,
                id.with("static-colour"),
                "Static colour",
                static_colour,
                &SavedCynosaColour::STATIC_CHOICES,
                ui.available_width(),
            );
        });
        let breathing_column = &mut columns[1];
        field_label(breathing_column, id, "Breathing colour");
        breathing_column.add_enabled_ui(*active == SavedCynosaEffectMode::Breathing, |ui| {
            w::dropdown(
                ui,
                id.with("breathing-colour"),
                "Breathing colour",
                breathing_colour,
                &SavedCynosaColour::BREATHING_CHOICES,
                ui.available_width(),
            );
        });
    });
    ui.add_space(theme::GAP);
}

fn field_label(ui: &mut Ui, id: Id, label: &str) {
    hint(ui, id.with(label), ui.cursor().min, label);
    ui.add_space(p::CONTROL_LABEL_GAP);
}

fn rgb(colour: SavedEffectColor) -> Option<Rgb> {
    match colour {
        SavedEffectColor::Blank => None,
        SavedEffectColor::Rgb(value) => Some(value),
    }
}

pub(super) fn display_colour(effect: Effect) -> Option<Rgb> {
    match effect {
        Effect::Static { color } | Effect::Reactive { color, .. } | Effect::Ripple { color } => {
            Some(color)
        }
        Effect::Breathing {
            first,
            random: false,
            ..
        }
        | Effect::Starlight {
            first,
            random: false,
            ..
        }
        | Effect::Tidal {
            first,
            random: false,
            ..
        } => rgb(first),
        _ => None,
    }
}
