// Proposed src/ui/theme.rs for the egui build. Not compiled: check it against the egui version you pin.
// Fonts (all OFL) go in assets/fonts: Inter-Regular, Inter-Medium, Inter-SemiBold, SpaceGrotesk-SemiBold, JetBrainsMono-Medium.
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
