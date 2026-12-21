//! Design tokens and font registration from docs/design/HANDOFF.md.
//! Custom widgets use these tokens; toolkit defaults are only a baseline.
use eframe::egui::Color32;

pub const BASE: Color32 = Color32::from_rgb(9, 9, 12); // Window ground
pub const CHROME: Color32 = Color32::from_rgb(12, 12, 16); // Title bar, rail, side panes, bottom strip, segmented control well, code and log wells
pub const PANEL: Color32 = Color32::from_rgb(17, 17, 22); // Cards
pub const RAISED: Color32 = Color32::from_rgb(25, 25, 32); // Controls, selected rows, stage buttons
pub const HOVER: Color32 = Color32::from_rgb(35, 35, 44); // Hovered control, active segment, number chips
pub const LINE: Color32 = Color32::from_rgb(31, 31, 39); // 1 px hairlines, card strokes, table rules
pub const LINE_STRONG: Color32 = Color32::from_rgb(46, 46, 57); // Control strokes, slider rail, dot grid, toggle off
pub const TEXT: Color32 = Color32::from_rgb(243, 243, 246); // Primary text, slider thumb
pub const MUTED: Color32 = Color32::from_rgb(163, 163, 178); // Secondary text
pub const FAINT: Color32 = Color32::from_rgb(138, 138, 153); // Caps labels, units, placeholders
pub const ACCENT: Color32 = Color32::from_rgb(165, 148, 255); // Primary action, selection, focus ring, active nav icon
pub const ACCENT_INK: Color32 = Color32::from_rgb(16, 14, 31); // Text and icons on ACCENT
pub const ACCENT_TINT: Color32 = Color32::from_rgb(27, 24, 48); // Selected tile fill, accent badge fill, recording banner
pub const OK: Color32 = Color32::from_rgb(95, 217, 166); // Connected, fully mapped, success
pub const OK_TINT: Color32 = Color32::from_rgb(18, 38, 31); // OK badge fill
pub const CAUTION: Color32 = Color32::from_rgb(255, 181, 71); // Partly mapped, needs action
pub const CAUTION_TINT: Color32 = Color32::from_rgb(42, 32, 15); // CAUTION badge fill
pub const DANGER: Color32 = Color32::from_rgb(255, 123, 110); // Failed writes, recording, destructive button fill
pub const DANGER_TINT: Color32 = Color32::from_rgb(42, 22, 20); // DANGER badge fill
pub const DANGER_INK: Color32 = Color32::from_rgb(31, 11, 9); // Text on a DANGER button
pub const FLOAT: Color32 = Color32::from_rgb(28, 28, 36); // Floating dock, toasts
pub const MODAL: Color32 = Color32::from_rgb(21, 21, 27); // Dialogs, search palette
pub const ART_BODY: Color32 = Color32::from_rgb(24, 24, 31); // Device art fill
pub const ART_STROKE: Color32 = Color32::from_rgb(142, 142, 156); // Device art outline
pub const ART_DETAIL: Color32 = Color32::from_rgb(90, 90, 104); // Device art inner strokes
pub const KEY_STROKE: Color32 = Color32::from_rgb(58, 58, 71); // Key outline in the Keys view

pub const TITLE_BAR: f32 = 48.;
pub const RAIL: f32 = 68.;
pub const SIDE_PANE: f32 = 232.;
pub const RADIUS_CONTROL: f32 = 9.;
pub const RADIUS_CARD: f32 = 12.;
pub const RADIUS_STAGE: f32 = 14.;
pub const CONTROL_HEIGHT: f32 = 32.;
pub const GAP: f32 = 16.;

pub const WINDOW_SIZE: [f32; 2] = [1280., 800.];
/// Keep the fixed keyboard editor and its layer controls reachable.
pub const WINDOW_MIN_SIZE: [f32; 2] = [
    RAIL + SIDE_PANE + metrics::PAGE_PAD_X * 2. + keyboard::EDITOR_ART[0],
    TITLE_BAR
        + metrics::PAGE_PAD_Y * 2.
        + mouse::HEADER_HEIGHT
        + metrics::KEYBOARD_STAGE_HEIGHT
        + GAP
        + keyboard::LAYER_CARD_HEIGHT,
];

pub const ACCENT_CYAN_TINT: Color32 = Color32::from_rgb(17, 34, 37);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(92, 225, 230);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(255, 181, 71);
pub const ACCENT_CORAL: Color32 = Color32::from_rgb(255, 122, 89);
pub const LIGHTING_SWATCHES: [Color32; 7] = [
    Color32::from_rgb(255, 92, 138),
    CAUTION,
    OK,
    ACCENT_CYAN,
    Color32::from_rgb(127, 178, 255),
    ACCENT,
    TEXT,
];
pub const SCRIM_RGB: [u8; 3] = [5, 5, 8];
pub const SCRIM_ALPHA: u8 = 173;
pub fn scrim() -> Color32 {
    Color32::from_rgba_unmultiplied(SCRIM_RGB[0], SCRIM_RGB[1], SCRIM_RGB[2], SCRIM_ALPHA)
}

pub mod metrics {
    pub const HAIRLINE: f32 = 1.;
    pub const FOCUS_WIDTH: f32 = 2.;
    pub const FOCUS_OFFSET: f32 = 2.;
    pub const PROFILE_SWITCHER_WIDTH: f32 = 200.;
    pub const TITLE_GAP: f32 = 12.;
    pub const RAIL_PAD_X: f32 = 8.;
    pub const RAIL_PAD_Y: f32 = 10.;
    pub const RAIL_ITEM_RADIUS: f32 = 10.;
    pub const RAIL_ICON: f32 = 20.;
    pub const SIDE_PADDING: f32 = 14.;
    pub const SIDE_ART_HEIGHT: f32 = 144.;
    pub const PAGE_PAD_Y: f32 = 24.;
    pub const PAGE_PAD_X: f32 = 28.;
    pub const FULL_PAGE_PAD_X: f32 = 32.;
    pub const CARD_PADDING: f32 = 16.;
    pub const CARD_GAP: f32 = 12.;
    pub const BUTTON_PAD_X: f32 = 12.;
    pub const PRIMARY_HOVER_BRIGHTNESS: f32 = 1.06;
    pub const BUTTON_PAD_Y: f32 = 7.;
    pub const ICON_BUTTON: f32 = 32.;
    pub const NUMBER_HEIGHT: f32 = 28.;
    pub const NUMBER_RADIUS: f32 = 8.;
    pub const TOGGLE_WIDTH: f32 = 32.;
    pub const TOGGLE_HEIGHT: f32 = 18.;
    pub const TOGGLE_KNOB: f32 = 12.;
    pub const SLIDER_RAIL: f32 = 4.;
    pub const SLIDER_THUMB: f32 = 14.;
    pub const SEGMENT_PADDING: f32 = 3.;
    pub const SEGMENT_RADIUS: f32 = 10.;
    pub const SEGMENT_HEIGHT: f32 = 26.;
    pub const SEGMENT_ITEM_RADIUS: f32 = 7.;
    pub const SEGMENT_PAD_X: f32 = 11.;
    pub const BADGE_HEIGHT: f32 = 20.;
    pub const BADGE_ICON: f32 = 12.;
    pub const BADGE_GAP: f32 = 5.;
    pub const BADGE_RADIUS: f32 = 6.;
    pub const BADGE_PAD_X: f32 = 7.;
    pub const LIST_ROW_HEIGHT: f32 = 36.;
    pub const LIST_ROW_RADIUS: f32 = 9.;
    pub const TABLE_HEADER: f32 = 30.;
    pub const TABLE_ROW: f32 = 44.;
    pub const TABLE_CELL_PAD: f32 = 12.;
    pub const KEY_VALUE_HEIGHT: f32 = 38.;
    pub const NUMBER_CHIP: f32 = 22.;
    pub const GRID_DOT: f32 = 1.;
    pub const GRID_PITCH: f32 = 16.;
    pub const GRID_OFFSET: f32 = 8.;
    pub const DEVICE_STAGE_HEIGHT: f32 = 520.;
    pub const KEYBOARD_STAGE_HEIGHT: f32 = 304.;
    pub const HOME_TILE_WIDTH: f32 = 360.;
    pub const HOME_STAGE_HEIGHT: f32 = 280.;
    pub const HOME_STAGE_RADIUS: f32 = 16.;
    pub const HOME_TILE_GAP: f32 = 34.;
    pub const EFFECT_HEIGHT: f32 = 36.;
    pub const SWATCH_SIZE: f32 = 30.;
    pub const SWATCH_RADIUS: f32 = 8.;
    pub const SWATCH_STROKE: f32 = 2.;
    pub const SENSITIVITY_STAGE_HEIGHT: f32 = 92.;
    pub const SENSITIVITY_STAGE_RADIUS: f32 = 10.;
    pub const KEY_UNIT: f32 = 44.;
    pub const KEY_SIZE: f32 = 40.;
    pub const KEY_GAP: f32 = 4.;
    pub const KEY_RADIUS: f32 = 6.;
    pub const KEYBOARD_RADIUS: f32 = 14.;
    pub const KEYBOARD_INSET: f32 = 12.;
    pub const FLOAT_RADIUS: f32 = 14.;
    pub const FLOAT_BOTTOM: f32 = 16.;
    pub const FLOAT_SHADOW_OFFSET: f32 = 14.;
    pub const FLOAT_SHADOW_BLUR: f32 = 36.;
    pub const FLOAT_SHADOW_ALPHA: u8 = 140;
    pub const DIALOG_RADIUS: f32 = 14.;
    pub const DIALOG_PADDING: f32 = 20.;
    pub const DIALOG_CONFIRM_WIDTH: f32 = 440.;
    pub const DIALOG_FORM_WIDTH: f32 = 520.;
    pub const SEARCH_WIDTH: f32 = 600.;
    pub const DIALOG_SHADOW_OFFSET: f32 = 24.;
    pub const DIALOG_SHADOW_BLUR: f32 = 60.;
    pub const DIALOG_SHADOW_ALPHA: u8 = 153;
    pub const TOAST_WIDTH: f32 = 380.;
    pub const TOAST_RADIUS: f32 = 12.;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Accent {
    #[default]
    Lavender,
    Cyan,
    Amber,
    Coral,
}
impl Accent {
    pub const ALL: [Self; 4] = [Self::Lavender, Self::Cyan, Self::Amber, Self::Coral];
    pub fn key(self) -> &'static str {
        match self {
            Self::Lavender => "violet",
            Self::Cyan => "cyan",
            Self::Amber => "amber",
            Self::Coral => "coral",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Lavender => "Violet",
            Self::Cyan => "Cyan",
            Self::Amber => "Amber",
            Self::Coral => "Coral",
        }
    }
    pub fn tint(self) -> Color32 {
        match self {
            Self::Lavender => ACCENT_TINT,
            Self::Cyan => ACCENT_CYAN_TINT,
            Self::Amber => CAUTION_TINT,
            Self::Coral => DANGER_TINT,
        }
    }
    pub fn color(self) -> Color32 {
        match self {
            Self::Lavender => ACCENT,
            Self::Cyan => ACCENT_CYAN,
            Self::Amber => ACCENT_AMBER,
            Self::Coral => ACCENT_CORAL,
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub enum FontRole {
    PageTitle,
    StageNumber,
    HomeDeviceName,
    EmptyTitle,
    ProfileTitle,
    DialogTitle,
    MacroName,
    OverviewValue,
    SearchQuery,
    SearchResult,
    Brand,
    SectionHeading,
    Body,
    BodyStrong,
    BodyLarge,
    Button,
    Hint,
    Badge,
    RailLabel,
    Caps,
    Mono,
    Chip,
    KeyboardKey,
    KeyboardKeySmall,
}
impl FontRole {
    pub fn size(self) -> f32 {
        match self {
            Self::PageTitle => 24.,
            Self::StageNumber => 26.,
            Self::HomeDeviceName => 22.,
            Self::EmptyTitle => 20.,
            Self::ProfileTitle => 17.,
            Self::DialogTitle | Self::MacroName => 16.,
            Self::OverviewValue | Self::SearchQuery => 15.,
            Self::Brand | Self::SectionHeading | Self::BodyLarge => 14.,
            Self::Body | Self::BodyStrong => 13.,
            Self::Button | Self::SearchResult => 12.5,
            Self::Hint => 12.,
            Self::Badge | Self::Chip => 11.,
            Self::RailLabel | Self::Caps => 10.5,
            Self::Mono => 11.5,
            Self::KeyboardKey => 11.,
            Self::KeyboardKeySmall => 9.,
        }
    }
    pub fn face(self) -> &'static str {
        match self {
            Self::PageTitle
            | Self::StageNumber
            | Self::HomeDeviceName
            | Self::EmptyTitle
            | Self::ProfileTitle
            | Self::Brand
            | Self::MacroName => "Space Grotesk SemiBold",
            Self::Body | Self::Hint | Self::BodyLarge | Self::SearchQuery => "Inter Regular",
            Self::RailLabel | Self::SearchResult => "Inter Medium",
            Self::Caps | Self::Mono | Self::Chip => "JetBrains Mono Medium",
            _ => "Inter SemiBold",
        }
    }
    pub fn id(self) -> eframe::egui::FontId {
        eframe::egui::FontId::new(
            self.size(),
            eframe::egui::FontFamily::Name(self.face().into()),
        )
    }
    pub fn format(self, color: Color32) -> eframe::egui::text::TextFormat {
        let tracking = match self {
            Self::PageTitle | Self::HomeDeviceName | Self::EmptyTitle => -0.02,
            Self::Brand => -0.01,
            Self::Caps => 0.08,
            _ => 0.,
        };
        eframe::egui::text::TextFormat {
            font_id: self.id(),
            color,
            extra_letter_spacing: self.size() * tracking,
            line_height: if matches!(self, Self::Body | Self::BodyStrong | Self::BodyLarge) {
                Some(self.size() * 1.4)
            } else {
                None
            },
            ..Default::default()
        }
    }
}

pub fn font_definitions() -> eframe::egui::FontDefinitions {
    use eframe::egui::epaint::text::{FontTweak, VariationCoords};
    use eframe::egui::{FontData, FontDefinitions, FontFamily};
    let mut definitions = FontDefinitions::default();
    let proportional = definitions
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mono = definitions
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter-Variable.ttf");
    const SPACE: &[u8] = include_bytes!("../../assets/fonts/SpaceGrotesk-Variable.ttf");
    const JETBRAINS: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMono-Variable.ttf");
    for (name, bytes, weight, is_mono) in [
        ("Inter Regular", INTER, 400., false),
        ("Inter Medium", INTER, 500., false),
        ("Inter SemiBold", INTER, 600., false),
        ("Space Grotesk SemiBold", SPACE, 600., false),
        ("JetBrains Mono Medium", JETBRAINS, 500., true),
    ] {
        let data = FontData::from_static(bytes).tweak(FontTweak {
            coords: VariationCoords::new([(b"wght", weight)]),
            ..Default::default()
        });
        definitions
            .font_data
            .insert(name.into(), std::sync::Arc::new(data));
        let mut chain = vec![name.to_owned()];
        chain.extend(if is_mono {
            mono.clone()
        } else {
            proportional.clone()
        });
        definitions
            .families
            .insert(FontFamily::Name(name.into()), chain);
    }
    let mut body = vec!["Inter Regular".into()];
    body.extend(proportional);
    definitions.families.insert(FontFamily::Proportional, body);
    let mut code = vec!["JetBrains Mono Medium".into()];
    code.extend(mono);
    definitions.families.insert(FontFamily::Monospace, code);
    definitions
}
pub fn install(ctx: &eframe::egui::Context, accent: Accent) {
    use eframe::egui::{self, Stroke, TextStyle};
    ctx.set_fonts(font_definitions());
    let mut style = egui::Style::default();
    style
        .text_styles
        .insert(TextStyle::Body, FontRole::Body.id());
    style
        .text_styles
        .insert(TextStyle::Button, FontRole::Button.id());
    style
        .text_styles
        .insert(TextStyle::Heading, FontRole::PageTitle.id());
    style
        .text_styles
        .insert(TextStyle::Small, FontRole::Hint.id());
    style
        .text_styles
        .insert(TextStyle::Monospace, FontRole::Mono.id());
    style.spacing.item_spacing = egui::vec2(GAP, metrics::CARD_GAP);
    style.spacing.button_padding = egui::vec2(metrics::BUTTON_PAD_X, metrics::BUTTON_PAD_Y);
    style.spacing.interact_size = egui::vec2(CONTROL_HEIGHT, CONTROL_HEIGHT);
    style.spacing.slider_rail_height = metrics::SLIDER_RAIL;
    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.weak_text_color = Some(MUTED);
    visuals.warn_fg_color = CAUTION;
    visuals.error_fg_color = DANGER;
    visuals.text_edit_bg_color = Some(RAISED);
    visuals.panel_fill = BASE;
    visuals.window_fill = MODAL;
    visuals.extreme_bg_color = CHROME;
    visuals.faint_bg_color = PANEL;
    visuals.code.bg_color = CHROME;
    visuals.hyperlink_color = accent.color();
    visuals.selection.bg_fill = accent.tint();
    visuals.selection.stroke = Stroke::new(metrics::FOCUS_WIDTH, accent.color());
    visuals.window_stroke = Stroke::new(metrics::HAIRLINE, LINE_STRONG);
    visuals.window_corner_radius = egui::CornerRadius::from(metrics::DIALOG_RADIUS);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.bg_fill = RAISED;
        widget.weak_bg_fill = RAISED;
        widget.bg_stroke = Stroke::new(metrics::HAIRLINE, LINE_STRONG);
        widget.fg_stroke = Stroke::new(metrics::HAIRLINE, TEXT);
        widget.corner_radius = egui::CornerRadius::from(RADIUS_CONTROL);
    }
    visuals.widgets.hovered.bg_fill = HOVER;
    visuals.widgets.hovered.weak_bg_fill = HOVER;
    visuals.widgets.active.bg_fill = HOVER;
    visuals.widgets.active.weak_bg_fill = HOVER;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(metrics::HAIRLINE, LINE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(metrics::HAIRLINE, TEXT);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, metrics::DIALOG_SHADOW_OFFSET as i8],
        blur: metrics::DIALOG_SHADOW_BLUR as u8,
        spread: 0,
        color: Color32::from_black_alpha(metrics::DIALOG_SHADOW_ALPHA),
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, metrics::FLOAT_SHADOW_OFFSET as i8],
        blur: metrics::FLOAT_SHADOW_BLUR as u8,
        spread: 0,
        color: Color32::from_black_alpha(metrics::FLOAT_SHADOW_ALPHA),
    };
    style.visuals = visuals;
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_global_style(style);
}

/// Additional shell metrics transcribed from the exact HTML reference.
pub mod shell {
    pub const RESIZE_EDGE: f32 = 6.;
    pub const RESIZE_CORNER: f32 = 16.;
    pub const ZERO: f32 = 0.;
    pub const TITLE_LEFT: f32 = 14.;
    pub const TITLE_RIGHT: f32 = 6.;
    pub const BRAND_GAP: f32 = 9.;
    pub const LOGO: f32 = 22.;
    pub const PROFILE_LABEL_GAP: f32 = 10.;
    pub const ROW_GAP: f32 = 8.;
    pub const WINDOW_BUTTON_WIDTH: f32 = 34.;
    pub const WINDOW_BUTTON_HEIGHT: f32 = 30.;
    pub const WINDOW_BUTTON_RADIUS: f32 = 7.;
    pub const WINDOW_ICON: f32 = 15.;
    pub const MAXIMIZE_ICON: f32 = 13.;
    pub const SEARCH_WIDTH: f32 = 138.;
    pub const STATUS_WIDTH: f32 = 72.;
    pub const STATUS_DOT: f32 = 7.;
    pub const STATUS_DOT_GAP: f32 = 6.;
    pub const SEARCH_ICON: f32 = 14.;
    pub const KEY_HINT_WIDTH: f32 = 51.;
    pub const KEY_HINT_HEIGHT: f32 = 20.;
    pub const KEY_HINT_RADIUS: f32 = 5.;
    pub const RAIL_ITEM_HEIGHT: f32 = 56.;
    pub const RAIL_ITEM_GAP: f32 = 4.;
    pub const RAIL_ICON_TOP: f32 = 9.;
    pub const RAIL_LABEL_TOP: f32 = 34.;
    pub const SIDE_BACK_HEIGHT: f32 = 24.;
    pub const SIDE_MODEL_GAP: f32 = 14.;
    pub const SIDE_MODEL_HEIGHT: f32 = 18.;
    pub const SIDE_CONNECTION_HEIGHT: f32 = 17.;
    pub const SIDE_NAV_GAP: f32 = 2.;
    pub const SIDE_NAV_TOP: f32 = 14.;
    pub const SIDE_NAV_INSET: f32 = 10.;
    pub const SIDE_INDEX_WIDTH: f32 = 18.;
    pub const SIDE_FOOTER_HEIGHT: f32 = 55.;
    pub const SIDE_FOOTER_TOP: f32 = 14.;
    pub const DOCK_PADDING: f32 = 7.;
    pub const DOCK_LEFT_PADDING: f32 = 14.;
    pub const DOCK_GAP: f32 = 8.;
    pub const DOCK_LABEL_GAP: f32 = 9.;
    pub const DOCK_SEPARATOR_HEIGHT: f32 = 20.;
    pub const DOCK_SEPARATOR_MARGIN: f32 = 4.;
    pub const DOCK_HEIGHT: f32 = 48.;
    pub const TOAST_RIGHT: f32 = 20.;
    pub const TOAST_BOTTOM: f32 = 20.;
    pub const TOAST_GAP: f32 = 10.;
    pub const TOAST_PADDING_X: f32 = 14.;
    pub const TOAST_PADDING_Y: f32 = 12.;
    pub const TOAST_CLOSE: f32 = 22.;
    pub const TOAST_LINE_HEIGHT: f32 = 17.;
    pub const BODY_LINE_HEIGHT: f32 = 18.2;
    pub const DIALOG_GAP: f32 = 16.;
    pub const DIALOG_ACTION_GAP: f32 = 10.;
}
pub fn float_shadow() -> eframe::egui::epaint::Shadow {
    eframe::egui::epaint::Shadow {
        offset: [0, metrics::FLOAT_SHADOW_OFFSET as i8],
        blur: metrics::FLOAT_SHADOW_BLUR as u8,
        spread: 0,
        color: Color32::from_black_alpha(metrics::FLOAT_SHADOW_ALPHA),
    }
}
pub fn dialog_shadow() -> eframe::egui::epaint::Shadow {
    eframe::egui::epaint::Shadow {
        offset: [0, metrics::DIALOG_SHADOW_OFFSET as i8],
        blur: metrics::DIALOG_SHADOW_BLUR as u8,
        spread: 0,
        color: Color32::from_black_alpha(metrics::DIALOG_SHADOW_ALPHA),
    }
}

/// Installed accent; keeps custom widgets aligned with the user's theme choice.
pub fn accent(ui: &eframe::egui::Ui) -> Color32 {
    ui.visuals().hyperlink_color
}

pub fn accent_tint(ui: &eframe::egui::Ui) -> Color32 {
    ui.visuals().selection.bg_fill
}
/// Update only appearance; device lighting settings remain independent.
pub fn apply_accent(ctx: &eframe::egui::Context, accent: Accent) {
    if ctx.global_style().visuals.hyperlink_color != accent.color() {
        ctx.global_style_mut(|style| {
            style.visuals.hyperlink_color = accent.color();
            style.visuals.selection.bg_fill = accent.tint();
            style.visuals.selection.stroke =
                eframe::egui::Stroke::new(metrics::FOCUS_WIDTH, accent.color());
        });
        ctx.request_repaint();
    }
}

/// Artwork geometry and displayed sizes transcribed from the supplied SVG/HTML.
pub mod art {
    pub const MOUSE_VIEWBOX: [f32; 2] = [400., 340.];
    pub const KEYBOARD_VIEWBOX: [f32; 2] = [724., 284.];
    pub const HEADSET_VIEWBOX: [f32; 2] = [400., 340.];
    pub const HOME_MOUSE: [f32; 2] = [270., 230.];
    pub const HOME_KEYBOARD: [f32; 2] = [324., 127.];
    pub const HOME_HEADSET: [f32; 2] = [250., 212.];
    pub const SIDE_MOUSE: [f32; 2] = [160., 136.];
    pub const SIDE_KEYBOARD: [f32; 2] = [196., 77.];
    pub const SIDE_HEADSET: [f32; 2] = [150., 128.];
}

/// Home/first-run geometry from the supplied Main, HomeList, HomeEmpty and Setup HTML.
pub mod home {
    pub const HEADER_HEIGHT: f32 = 46.;
    pub const HEADER_SUBTITLE: f32 = 30.;
    pub const HEADER_BUTTON_TOP: f32 = 7.;
    pub const TILE_TOP: f32 = 20.;
    pub const TILE_HEIGHT: f32 = 414.;
    pub const TYPE_TOP: f32 = 298.;
    pub const NAME_TOP: f32 = 318.;
    pub const STATUS_TOP: f32 = 350.;
    pub const ACTION_TOP: f32 = 380.;
    pub const TILE_RADIUS: f32 = 18.;
    pub const FOOTER_HEIGHT: f32 = 60.;
    pub const FOOTER_PADDING: f32 = 16.;
    pub const TABLE_INSET: f32 = 4.;
    pub const TABLE_WIDTH: f32 = 1140.;
    pub const TABLE_COLUMNS: [f32; 7] = [76., 205., 160., 103., 274., 191., 131.];
    pub const TABLE_ROW: f32 = 64.;
    pub const THUMBNAIL: [f32; 2] = [52., 44.];
    pub const EMPTY_WIDTH: f32 = 440.;
    pub const EMPTY_HEIGHT: f32 = 184.;
    pub const EMPTY_ICON: f32 = 56.;
    pub const EMPTY_ICON_SIZE: f32 = 22.;
    pub const EMPTY_RADIUS: f32 = 16.;
    pub const EMPTY_DASH: f32 = 3.;
    pub const CURVE_SEGMENTS: usize = 8;
    pub const EMPTY_TITLE: f32 = 70.;
    pub const EMPTY_COPY: f32 = 102.;
    pub const EMPTY_ACTIONS: f32 = 152.;
    pub const BUTTON_GAP: f32 = 10.;
    pub const ICON_GAP: f32 = 7.;
    pub const BUTTON_ICON: f32 = 14.;
    pub const SETUP_WIDTH: f32 = 640.;
    pub const SETUP_HEIGHT: f32 = 520.;
    pub const SETUP_TITLE: f32 = 20.;
    pub const SETUP_INTRO: f32 = 58.;
    pub const SETUP_CARD: f32 = 114.;
    pub const SETUP_ROW: f32 = 118.;
    pub const SETUP_FOOTER: f32 = 490.;
    pub const SETUP_CONTENT_INSET: f32 = 53.;
    pub const SETUP_DESCRIPTION: f32 = 44.;
    pub const SETUP_COMMAND: f32 = 70.;
    pub const SETUP_COPY_WIDTH: f32 = 80.;
    pub const SETUP_GAP: f32 = 8.;
}

/// Mouse-page geometry from the six supplied HTML references.
pub mod mouse {
    pub const ONBOARD_PROFILE_WIDTH: f32 = 120.;
    pub const HEADER_HEIGHT: f32 = 62.;
    pub const SUBTITLE_Y: f32 = 30.;
    pub const OVERVIEW_RIGHT: f32 = 360.;
    pub const OVERVIEW_CARD: f32 = 90.;
    pub const BATTERY_CARD: f32 = 85.;
    pub const BATTERY_BAR: f32 = 4.;
    pub const BATTERY_VALUE_Y: f32 = 27.;
    pub const BATTERY_BAR_Y: f32 = 54.;
    pub const CARD_PAD_Y: f32 = 14.;
    pub const CARD_VALUE_Y: f32 = 23.;
    pub const CARD_HINT_Y: f32 = 49.;
    pub const ART_OVERVIEW: [f32; 2] = [400., 340.];
    pub const ART_BUTTONS: [f32; 2] = [430., 366.];
    pub const ART_LIGHTING: [f32; 2] = [440., 374.];
    pub const ART_DISCONNECTED: [f32; 2] = [200., 170.];
    pub const ART_PROFILE_Y: f32 = 180.;
    pub const ART_PREVIEW_Y: f32 = 190.;
    pub const ANCHOR_SCALE: f32 = 1000.;
    pub const BUTTON_GRID_PITCH: f32 = 34.;
    pub const BUTTON_GROUP_OFFSET: f32 = 76.;
    pub const TRINITY_PLATE_COLUMN_OFFSET: f32 = 150.;
    pub const TRINITY_SEVEN_BUTTON_RING_CENTER_Y: f32 = 2.25;
    pub const TRINITY_SEVEN_BUTTON_RING: [[f32; 2]; 7] = [
        [-0.40, -1.20],
        [0.85, -0.85],
        [1.25, 0.],
        [-1.20, -0.55],
        [-1.20, 0.55],
        [-0.25, 1.20],
        [0.85, 0.85],
    ];
    pub const TOP_BUTTON_CALLOUTS: [[[f32; 2]; 2]; 5] = [
        [[240., 271.], [405., 285.]],
        [[760., 271.], [595., 285.]],
        [[760., 153.], [525., 250.]],
        [[760., 410.], [518., 370.]],
        [[760., 548.], [518., 400.]],
    ];
    pub const WHEEL_CALLOUTS: [[[f32; 2]; 2]; 4] = [
        [[240., 155.], [470., 245.]],
        [[630., 66.], [522., 245.]],
        [[390., 66.], [486., 212.]],
        [[510., 66.], [501., 273.]],
    ];
    pub const SIDE_BUTTON_CALLOUTS: [[[f32; 2]; 2]; 2] =
        [[[209., 486.], [313., 486.]], [[209., 586.], [313., 586.]]];
    pub const CLUTCH_CALLOUT: [[f32; 2]; 2] = [[120., 390.], [313., 418.]];
    pub const NAGA_V3_EXTRA_RIGHT_CALLOUTS: [[[f32; 2]; 2]; 2] =
        [[[920., 475.], [687., 486.]], [[920., 655.], [687., 586.]]];
    pub const NAGA_V3_WHEEL_MODE_CALLOUT: [[f32; 2]; 2] = [[880., 340.], [518., 330.]];
    pub const AI_PROMPT_LEFT_CALLOUT: [[f32; 2]; 2] = [[120., 670.], [313., 630.]];
    pub const AI_PROMPT_RIGHT_CALLOUT: [[f32; 2]; 2] = [[880., 670.], [687., 630.]];
    pub const RIGHT_SIDE_BUTTON_CALLOUTS: [[[f32; 2]; 2]; 2] =
        [[[791., 486.], [687., 486.]], [[791., 586.], [687., 586.]]];
    pub const CALL_OUT_RADIUS: f32 = 12.;
    pub const SENSITIVITY_HEIGHT: f32 = 233.;
    pub const SENSITIVITY_STAGES_Y: f32 = 51.;
    pub const SENSITIVITY_SLIDER_Y: f32 = 162.;
    pub const SENSITIVITY_XY_Y: f32 = 188.;
    pub const STAGE_GAP: f32 = 10.;
    pub const STAGE_COLUMNS: usize = 5;
    pub const STAGE_PADDING: f32 = 12.;
    pub const STAGE_REMOVE: f32 = 18.;
    pub const PERFORMANCE_ROW_HEIGHT: f32 = 177.;
    pub const CURVE_PREVIEW_HEIGHT: f32 = 104.;
    pub const WHEEL_POINT_STEP: f64 = 0.1;
    pub const ASSIGN_MODE_WIDTH: f32 = 152.;
    pub const BROWSER_APPS_LIST_HEIGHT: f32 = 180.;
    pub const PERF_XY_WIDTH: f32 = 170.;
    pub const VALUE_WIDTH: f32 = 72.;
    pub const DPI_WIDTH: f32 = 92.;
    pub const FIELD_STEP: f32 = 67.;
    pub const CONTROL_LABEL_GAP: f32 = 24.;
    pub const BUTTONS_RIGHT: f32 = 440.;
    pub const TABLE_PAD_X: f32 = 4.;
    pub const TABLE_PAD_Y: f32 = 8.;
    pub const NUMBER_COLUMN: f32 = 46.;
    pub const NAME_COLUMN: f32 = 120.;
    pub const KEY_DIALOG_WIDTH: f32 = 440.;
    pub const LIGHTING_LEFT: f32 = 340.;
    pub const LIGHTING_EFFECT_GAP: f32 = 6.;
    pub const LIGHTING_ZONE_Y: f32 = 16.;
    pub const LIGHTING_EFFECT_Y: f32 = 91.;
    pub const LIGHTING_COLOUR_Y: f32 = 249.;
    pub const LIGHTING_HEX_Y: f32 = 307.;
    pub const LIGHTING_BRIGHTNESS_Y: f32 = 356.;
    pub const LIGHTING_PERIOD_Y: f32 = 423.;
    pub const HEX_WIDTH: f32 = 124.;
    pub const INFO_HEADING_HEIGHT: f32 = 32.;
    pub const LIGHTING_ART_OFFSET: f32 = 10.;
    pub const MAINTENANCE_ROW: f32 = 56.;
    pub const SUPPORT_WIDTH: f32 = 360.;
    pub const EMPTY_WIDTH: f32 = 440.;
    pub const EMPTY_ART_Y: f32 = -65.;
    pub const EMPTY_TITLE_Y: f32 = 46.;
    pub const EMPTY_BODY_Y: f32 = 70.;
    pub const EMPTY_BUTTON_Y: f32 = 117.;
    pub const DISCONNECTED_OPACITY: f32 = 0.45;
}

pub mod device_page {
    pub const MISSING_HEIGHT: f32 = 224.;
    pub const HELP_WIDTH: f32 = 380.;
    pub const HELP_HEIGHT: f32 = 158.;
    pub const EMPTY_ART_OFFSET: f32 = -65.;
}

/// Per-key drawing metrics from Keyboard/KeyboardKeys SVGs.
pub mod keyboard {
    pub const OVERVIEW_ART: [f32; 2] = [500., 196.];
    pub const EDITOR_ART: [f32; 2] = [700., 275.];
    pub const KEY_BADGE_PAD: f32 = 5.;
    pub const REMAP_TITLE_HEIGHT: f32 = 30.;
    pub const RIGHT_CARD: f32 = 420.;
    pub const LAYER_CARD_HEIGHT: f32 = 248.;
    pub const KEY_CARD_HEIGHT: f32 = 214.;
    pub const GAME_CARD_HEIGHT: f32 = 96.;
    pub const OVERVIEW_PROFILE_Y: f32 = 108.;
    pub const LAYER_ROW: f32 = 44.;
    pub const LAYER_GAP: f32 = 6.;
    pub const LAYER_ROW_INSET: f32 = 10.;
    pub const LAYER_LABEL_X: f32 = 34.;
    pub const EDITOR_EFFECT_Y: f32 = 37.;
    pub const EDITOR_SELECT_Y: f32 = 58.;
    pub const EDITOR_FIELD_Y: f32 = 105.;
    pub const EDITOR_FIELD_STEP: f32 = 63.;
    pub const FIELD_SLIDER_GAP: f32 = 16.;
    pub const COLOUR_GAP: f32 = 18.;
    pub const KEY_TYPE_Y: f32 = 36.;
    pub const KEY_TYPE_CONTROL_Y: f32 = 56.;
    pub const KEY_ASSIGN_Y: f32 = 104.;
    pub const KEY_ASSIGN_CONTROL_Y: f32 = 124.;
    pub const INFO_FIELD_WIDTH: f32 = 160.;
    pub const REMAP_KEY_COLUMN: f32 = 150.;
    pub const REMAP_RESET_COLUMN: f32 = 44.;
    pub const CASE_STROKE: f32 = 1.5;
    pub const REMAP_DOT: f32 = 3.;
    pub const REMAP_DOT_INSET: f32 = 6.;
    pub const LIT_INK_DARK: super::Color32 = super::Color32::BLACK;
    pub const LIT_INK_LIGHT: super::Color32 = super::Color32::WHITE;
}

/// Original headset dimensions and card spacing from the supplied references.
pub mod headset {
    pub const ART_OVERVIEW: [f32; 2] = [380., 323.];
    pub const ART_LIGHTING: [f32; 2] = [420., 357.];
    pub const ART_PROFILE_Y: f32 = 170.;
    pub const HELP_CARD_HEIGHT: f32 = 132.;
    pub const EQ_CARD_HEIGHT: f32 = 360.;
    pub const ENHANCEMENT_CARD_HEIGHT: f32 = 150.;
    pub const BALANCE_CARD_HEIGHT: f32 = 112.;
    pub const MICROPHONE_CARD_HEIGHT: f32 = 242.;
    pub const MICROPHONE_EQ_CARD_HEIGHT: f32 = 306.;
    pub const HELP_BODY_Y: f32 = 38.;
}

pub mod profiles {
    pub const HEADER: f32 = 62.;
    pub const MIN_CARD: f32 = 260.;
    pub const CARD_HEIGHT: f32 = 192.;
    pub const CARD_TITLE_HEIGHT: f32 = 26.;
    pub const CARD_DESC_Y: f32 = 55.;
    pub const CARD_ROWS_Y: f32 = 80.;
    pub const CARD_ROW: f32 = 32.;
    pub const SLOT_MIN_WIDTH: f32 = 120.;
    pub const SLOT_HEIGHT: f32 = 76.;
    pub const SLOT_GAP: f32 = 10.;
    pub const SLOT_CARD_HEIGHT: f32 = 158.;
    pub const SLOT_Y: f32 = 64.;
    pub const SLOT_PAD: f32 = 14.;
    pub const SLOT_LABEL_Y: f32 = 18.;
    pub const SLOT_VALUE_Y: f32 = 40.;
    pub const SECTION_GAP: f32 = 16.;
    pub const TABS_WIDTH: f32 = 186.;
    pub const BUTTON_GAP: f32 = 10.;
    pub const HEADER_BUTTON_Y: f32 = 7.;
    pub const RULE_INSET: f32 = 4.;
    pub const RULE_NAME_FRACTION: f32 = 0.4;
    pub const RULE_PROFILE_FROM_RIGHT: f32 = 315.;
    pub const RULE_PROFILE_WIDTH: f32 = 176.;
    pub const RULE_TOGGLE_FROM_RIGHT: f32 = 115.;
    pub const RULE_REMOVE_FROM_RIGHT: f32 = 44.;
    pub const RULE_TOGGLE_WIDTH: f32 = 70.;
    pub const RULE_NOTE_HEIGHT: f32 = 40.;
    pub const FORM_WIDTH: f32 = 520.;
    pub const DELETE_WIDTH: f32 = 440.;
    pub const DELETE_HEIGHT: f32 = 164.;
    pub const FORM_GAP: f32 = 16.;
    pub const FORM_ROW: f32 = 38.;
    pub const FORM_ERROR: f32 = 40.;
    pub const IMPORT_LIST_MAX: f32 = 190.;
    pub const IMPORT_NAME_WIDTH: f32 = 280.;
    pub const REPORT_MAX: f32 = 200.;
    pub const ICON_SIZE: f32 = 14.;
    pub const ICON_GAP: f32 = 6.;
}
pub mod macros {
    pub const HEADER_HEIGHT: f32 = 36.;
    pub const NAME_WIDTH: f32 = 260.;
    pub const NAME_GAP: f32 = 12.;
    pub const SIDE_PAD: f32 = 14.;
    pub const LIST_Y: f32 = 60.;
    pub const LIST_ROW: f32 = 36.;
    pub const LIST_GAP: f32 = 2.;
    pub const FOOTER_HEIGHT: f32 = 64.;
    pub const BANNER_HEIGHT: f32 = 44.;
    pub const PLAYBACK_WIDTH: f32 = 280.;
    pub const PANEL_MIN_HEIGHT: f32 = 364.;
    pub const TABLE_PAD_X: f32 = 4.;
    pub const TABLE_PAD_Y: f32 = 8.;
    pub const TABLE_FOOTER: f32 = 54.;
    pub const TABLE_INDEX: f32 = 46.;
    pub const TABLE_ACTION: f32 = 150.;
    pub const TABLE_TIME: f32 = 90.;
    pub const TABLE_REMOVE: f32 = 44.;
    pub const OPTIONS_RUN_Y: f32 = 59.;
    pub const SPEED_LABEL_Y: f32 = 110.;
    pub const OPTIONS_SPEED_Y: f32 = 131.;
    pub const OPTIONS_DELAYS_Y: f32 = 168.;
    pub const OPTIONS_LINK_Y: f32 = 209.;
    pub const NUMBER_WIDTH: f32 = 72.;
    pub const OUTPUT_MAX_HEIGHT: f32 = 160.;
}

pub mod catalogue {
    pub const ZERO: f32 = 0.;
    pub const HEADER_BUTTON_Y: f32 = 7.;
    pub const FILTER_Y: f32 = 62.;
    pub const TABLE_Y: f32 = 112.;
    pub const SEARCH_WIDTH: f32 = 280.;
    pub const TABLE_PADDING: f32 = 4.;
    pub const COLUMNS: [f32; 7] = [0.197, 0.105, 0.105, 0.146, 0.187, 0.114, 0.146];
    pub const QUERY_LIMIT: usize = 256;
    pub const SEARCH_ICON: f32 = 14.;
    pub const SEARCH_ICON_X: f32 = 10.;
    pub const SEARCH_TEXT_X: f32 = 32.;
}

pub mod capture {
    pub const HEADER_BUTTON_Y: f32 = 7.;
    pub const BODY_Y: f32 = 62.;
    pub const GUIDE_WIDTH: f32 = 420.;
    pub const GUIDE_HEIGHT: f32 = 201.;
    pub const STEP_Y: f32 = 48.;
    pub const STEP_ROW: f32 = 52.;
    pub const STEP_TEXT_X: f32 = 50.;
    pub const STEP_BODY_Y: f32 = 20.;
    pub const STEP_BODY_HEIGHT: f32 = 36.;
    pub const MARKS_HEADER: f32 = 48.;
    pub const MARKS_ROW: f32 = 38.;
    pub const MIN_MARK_ROWS: usize = 2;
    pub const REPORTS_HEIGHT: f32 = 393.;
    pub const LOG_Y: f32 = 50.;
    pub const LOG_HEIGHT: f32 = 230.;
    pub const LOG_PAD: f32 = 10.;
    pub const LOG_ROW: f32 = 21.;
    pub const NEXT_LABEL_Y: f32 = 296.;
    pub const NEXT_INPUT_Y: f32 = 316.;
    pub const COUNTS_Y: f32 = 364.;
    pub const ERROR_HEIGHT: f32 = 100.;
    pub const PATH_LIMIT: usize = 4096;
    pub const MILLIS_PER_SECOND: u64 = 1000;
    pub const SECONDS_PER_MINUTE: u64 = 60;
}

pub mod settings {
    pub const ZERO: f32 = 0.;
    pub const BODY_Y: f32 = 62.;
    pub const LEFT_FRACTION: f32 = 0.5583;
    pub const GENERAL_HEIGHT: f32 = 216.;
    pub const GENERAL_ROWS_Y: f32 = 48.;
    pub const ROW: f32 = 38.;
    pub const INTENT_NOTE_WIDTH: f32 = 174.;
    pub const ACCENT_WIDTH: f32 = 140.;
    pub const DAEMON_HEIGHT: f32 = 230.;
    pub const STATUS_ROWS_Y: f32 = 62.;
    pub const CAPTURE_HEIGHT: f32 = 388.;
    pub const CAPTURE_INTRO_Y: f32 = 48.;
    pub const CAPTURE_INTRO_HEIGHT: f32 = 40.;
    pub const DEVICE_LABEL_Y: f32 = 96.;
    pub const DEVICE_CONTROL_Y: f32 = 116.;
    pub const LAST_CAPTION_Y: f32 = 162.;
    pub const LAST_LOG_Y: f32 = 180.;
    pub const LAST_LOG_HEIGHT: f32 = 148.;
    pub const LOG_PAD: f32 = 10.;
    pub const LOG_ROW: f32 = 21.;
    pub const PREVIEW_REPORTS: usize = 6;
    pub const CAPTURE_FOOTER_Y: f32 = 340.;
    pub const COUNTS_INSET: f32 = 9.;
    pub const ERROR_HEIGHT: f32 = 56.;
}

pub mod search {
    pub const ZERO: f32 = 0.;
    pub const TOP: f32 = 110.;
    pub const QUERY_HEIGHT: f32 = 52.;
    pub const HEADER_PAD: f32 = 16.;
    pub const HEADER_GAP: f32 = 12.;
    pub const INPUT_X: f32 = 46.;
    pub const ICON: f32 = 16.;
    pub const KEY_PAD: f32 = 6.;
    pub const KEY_HEIGHT: f32 = 20.;
    pub const KEY_RADIUS: f32 = 5.;
    pub const BODY_PAD: f32 = 8.;
    pub const FIRST_HEADER: f32 = 26.;
    pub const GROUP_HEADER: f32 = 30.;
    pub const HEADER_TEXT_Y: f32 = 8.;
    pub const ROW_HEIGHT: f32 = 38.;
    pub const ROW_GAP: f32 = 2.;
    pub const ROW_PAD: f32 = 10.;
    pub const DETAIL_MAX: f32 = 260.;
    pub const DETAIL_GAP: f32 = 12.;
    pub const MAX_RESULTS_HEIGHT: f32 = 400.;
    pub const EMPTY_HEIGHT: f32 = 48.;
    pub const ERROR_HEIGHT: f32 = 64.;
    pub const FOOTER_HEIGHT: f32 = 42.;
    pub const FOOTER_GAP: f32 = 6.;
    pub const FOOTER_SECTION_GAP: f32 = 14.;
    pub const QUERY_LIMIT: usize = 256;
}
