//! Key positions for the original Razinux full-size keyboard drawing.

use razinux_core::device::KeyDefinition;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
use razinux_core::ipc::keyboard_slot::CatalogueKey;

#[cfg_attr(
    feature = "keyboard-onboard-key-write-lab",
    derive(Debug, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub(crate) struct LayoutKey {
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    pub(crate) selector: Option<u8>,
    pub(crate) usage: u8,
    pub(crate) definition: KeyDefinition,
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub(crate) const US_ENGLISH: u8 = 1;

struct Keycap {
    usage: u8,
    label: &'static str,
    name: &'static str,
    width: f32,
    height: f32,
    top_overhang: Option<f32>,
}

const fn key(usage: u8, label: &'static str) -> Keycap {
    Keycap {
        usage,
        label,
        name: label,
        width: 1.,
        height: 1.,
        top_overhang: None,
    }
}

impl Keycap {
    const fn named(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    const fn wide(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    const fn overhang(mut self, width: f32) -> Self {
        self.top_overhang = Some(width);
        self
    }

    const fn tall(mut self) -> Self {
        self.height = 2.;
        self
    }
}

struct Row {
    x: f32,
    y: f32,
    caps: &'static [Keycap],
}

const fn row(x: f32, y: f32, caps: &'static [Keycap]) -> Row {
    Row { x, y, caps }
}

#[derive(Clone, Copy)]
pub(crate) enum Position {
    Ansi,
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    Iso(IsoLegends),
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
#[derive(Clone, Copy)]
pub(crate) enum IsoLegends {
    English,
    German,
    French,
    Nordic,
    Turkish,
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
impl IsoLegends {
    fn glyph(self, usage: u8) -> Option<&'static str> {
        // Keys are indexed by their USB position, independent of the printed legend.
        #[rustfmt::skip]
        let legends: &[(u8, &str)] = match self {
            Self::English => &[],
            Self::German => &[
                (28, "Z"), (29, "Y"), (45, "ß"), (46, "´"), (47, "Ü"), (48, "+"),
                (51, "Ö"), (52, "Ä"), (53, "^"), (56, "-"), (99, ","), (100, "<"),
            ],
            Self::French => &[
                (4, "Q"), (16, ","), (20, "A"), (26, "Z"), (29, "W"),
                (30, "&"), (31, "É"), (32, "\""), (33, "'"), (34, "("), (35, "-"),
                (36, "È"), (37, "_"), (38, "Ç"), (39, "À"), (45, ")"), (47, "^"),
                (48, "$"), (50, "*"), (51, "M"), (52, "Ù"), (53, "²"), (54, ";"),
                (55, ":"), (56, "!"), (100, "<"),
            ],
            Self::Nordic => &[
                (45, "+"), (46, "´"), (47, "Å"), (48, "¨"), (50, "'"),
                (51, "Ö/Ø"), (52, "Ä/Æ"), (53, "|"), (56, "-"), (99, ","), (100, "<"),
            ],
            Self::Turkish => &[
                (47, "Ğ"), (48, "Ü"), (50, ","), (51, "Ş"), (52, "İ"), (53, "\""),
                (54, "Ö"), (55, "Ç"), (56, "."), (99, ","), (100, "<"),
            ],
        };
        legends
            .iter()
            .find_map(|&(id, glyph)| (id == usage).then_some(glyph))
    }
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub(crate) fn observed_geometry(catalogue: &[CatalogueKey], position: Position) -> Vec<LayoutKey> {
    geometry(position, |usage| {
        catalogue
            .iter()
            .find(|key| key.default_usage == usage)
            .map_or((None, None), |key| (Some(key.input_id), Some(key.selector)))
    })
}

pub(crate) fn geometry(
    position: Position,
    binding: impl Fn(u8) -> (Option<&'static str>, Option<u8>),
) -> Vec<LayoutKey> {
    let typing_rows = match position {
        Position::Ansi => ANSI_TYPING_ROWS,
        #[cfg(feature = "keyboard-onboard-key-write-lab")]
        Position::Iso(_) => ISO_TYPING_ROWS,
    };
    let mut keys = Vec::new();
    for row in TOP_ROWS.iter().chain(typing_rows).chain(BOTTOM_ROWS) {
        let mut x = row.x;
        for cap in row.caps {
            let (name, _selector) = binding(cap.usage);
            let glyph = match position {
                Position::Ansi => None::<&str>,
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                Position::Iso(legends) => legends.glyph(cap.usage),
            };
            keys.push(LayoutKey {
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                selector: _selector,
                usage: cap.usage,
                definition: KeyDefinition {
                    code: name.map_or_else(|| format!("usb-keyboard-{}", cap.usage), str::to_owned),
                    name: if cap.name == cap.label {
                        glyph.unwrap_or(cap.name)
                    } else {
                        cap.name
                    }
                    .to_owned(),
                    label: glyph.unwrap_or(cap.label).to_owned(),
                    x,
                    y: row.y,
                    width: cap.width,
                    height: cap.height,
                    top_overhang: cap.top_overhang,
                },
            });
            x += cap.width;
        }
    }
    keys
}

/// Reuse the original Razinux keycap art with the measured compact physical layouts.
pub(crate) fn saved_digital_geometry(
    model: razinux_core::workspace::DigitalKeyboardModel,
) -> Vec<LayoutKey> {
    use razinux_core::{synapse4::saved_keyboard_name, workspace::DigitalKeyboardModel};
    if model == DigitalKeyboardModel::HuntsmanMiniJapanese {
        return japanese_mini_geometry();
    }
    let mut keys = geometry(Position::Ansi, |usage| (saved_keyboard_name(usage), None));
    let positions = match model {
        DigitalKeyboardModel::BlackWidowV3MiniHyperSpeed
        | DigitalKeyboardModel::BlackWidowV4MiniHyperSpeed => MINI_POSITIONS,
        DigitalKeyboardModel::Joro => JORO_POSITIONS,
        DigitalKeyboardModel::BlackWidowV475 => COMPACT_POSITIONS,
        DigitalKeyboardModel::HuntsmanMini => HUNTSMAN_MINI_POSITIONS,
        DigitalKeyboardModel::TurretXboxOne | DigitalKeyboardModel::TurretGearsOfWar5 => {
            TURRET_POSITIONS
        }
        _ => {
            keys.retain(|key| model.input_usages().contains(&key.usage) || key.usage == 227);
            if matches!(
                model,
                DigitalKeyboardModel::ProTypeUltra | DigitalKeyboardModel::CynosaPro
            ) {
                keys.push(display_only_key(0, 11.25, 5.25, 1.25, 1.));
            }
            return keys;
        }
    };
    positions
        .iter()
        .map(|position| {
            let (usage, x, y, width, height) = *position;
            let mut key = if usage < 4 {
                display_only_key(usage, x, y, width, height)
            } else {
                keys.remove(
                    keys.iter()
                        .position(|key| key.usage == usage)
                        .expect("known keyboard usage"),
                )
            };
            key.definition.x = x;
            key.definition.y = y;
            key.definition.width = width;
            key.definition.height = height;
            key
        })
        .collect()
}

// Ordinary USB key positions in rounded quarter-key units. The two
// display-only controls at usage 0 and 227 have no admitted input mapping.
type PhysicalKeyPosition = (u8, f32, f32, f32, f32);
// The Turret uses the measured compact tenkeyless layout, including its display-only Fn key.
// Reserved usages are local display identities for the two Fn keys and the
// unadmitted Screen Lock and Copilot controls. They never enter the editable set.
fn display_only_key(usage: u8, x: f32, y: f32, width: f32, height: f32) -> LayoutKey {
    let (label, name) = match usage {
        2 => ("Lock", "Screen Lock"),
        3 => ("AI", "Copilot"),
        _ => ("Fn", "Fn"),
    };
    LayoutKey {
        #[cfg(feature = "keyboard-onboard-key-write-lab")]
        selector: None,
        usage,
        definition: KeyDefinition {
            code: format!("display-only-{usage}"),
            name: name.into(),
            label: label.into(),
            x,
            y,
            width,
            height,
            top_overhang: None,
        },
    }
}

// Joro's half-height function row and bottom-row controls follow the original geometry.
const JORO_POSITIONS: &[PhysicalKeyPosition] = &[
    (41, 0.00, 0.00, 1.00, 0.50),
    (58, 1.00, 0.00, 1.00, 0.50),
    (59, 2.00, 0.00, 1.00, 0.50),
    (60, 3.00, 0.00, 1.00, 0.50),
    (61, 4.00, 0.00, 1.00, 0.50),
    (62, 5.00, 0.00, 1.00, 0.50),
    (63, 6.00, 0.00, 1.00, 0.50),
    (64, 7.00, 0.00, 1.00, 0.50),
    (65, 8.00, 0.00, 1.00, 0.50),
    (66, 9.00, 0.00, 1.00, 0.50),
    (67, 10.00, 0.00, 1.00, 0.50),
    (68, 11.00, 0.00, 1.00, 0.50),
    (69, 12.00, 0.00, 1.00, 0.50),
    (73, 13.00, 0.00, 1.00, 0.50),
    (76, 14.00, 0.00, 1.00, 0.50),
    (2, 15.00, 0.00, 1.00, 0.50),
    (53, 0.00, 0.50, 1.00, 1.00),
    (30, 1.00, 0.50, 1.00, 1.00),
    (31, 2.00, 0.50, 1.00, 1.00),
    (32, 3.00, 0.50, 1.00, 1.00),
    (33, 4.00, 0.50, 1.00, 1.00),
    (34, 5.00, 0.50, 1.00, 1.00),
    (35, 6.00, 0.50, 1.00, 1.00),
    (36, 7.00, 0.50, 1.00, 1.00),
    (37, 8.00, 0.50, 1.00, 1.00),
    (38, 9.00, 0.50, 1.00, 1.00),
    (39, 10.00, 0.50, 1.00, 1.00),
    (45, 11.00, 0.50, 1.00, 1.00),
    (46, 12.00, 0.50, 1.00, 1.00),
    (42, 13.00, 0.50, 1.50, 1.00),
    (75, 14.50, 0.50, 1.00, 1.00),
    (43, 0.00, 1.50, 1.50, 1.00),
    (20, 1.50, 1.50, 1.00, 1.00),
    (26, 2.50, 1.50, 1.00, 1.00),
    (8, 3.50, 1.50, 1.00, 1.00),
    (21, 4.50, 1.50, 1.00, 1.00),
    (23, 5.50, 1.50, 1.00, 1.00),
    (28, 6.50, 1.50, 1.00, 1.00),
    (24, 7.50, 1.50, 1.00, 1.00),
    (12, 8.50, 1.50, 1.00, 1.00),
    (18, 9.50, 1.50, 1.00, 1.00),
    (19, 10.50, 1.50, 1.00, 1.00),
    (47, 11.50, 1.50, 1.00, 1.00),
    (48, 12.50, 1.50, 1.00, 1.00),
    (49, 13.50, 1.50, 1.00, 1.00),
    (78, 14.50, 1.50, 1.00, 1.00),
    (57, 0.00, 2.50, 1.75, 1.00),
    (4, 1.75, 2.50, 1.00, 1.00),
    (22, 2.75, 2.50, 1.00, 1.00),
    (7, 3.75, 2.50, 1.00, 1.00),
    (9, 4.75, 2.50, 1.00, 1.00),
    (10, 5.75, 2.50, 1.00, 1.00),
    (11, 6.75, 2.50, 1.00, 1.00),
    (13, 7.75, 2.50, 1.00, 1.00),
    (14, 8.75, 2.50, 1.00, 1.00),
    (15, 9.75, 2.50, 1.00, 1.00),
    (51, 10.75, 2.50, 1.00, 1.00),
    (52, 11.75, 2.50, 1.00, 1.00),
    (40, 12.75, 2.50, 1.75, 1.00),
    (74, 14.50, 2.50, 1.00, 1.00),
    (225, 0.00, 3.50, 2.25, 1.00),
    (29, 2.25, 3.50, 1.00, 1.00),
    (27, 3.25, 3.50, 1.00, 1.00),
    (6, 4.25, 3.50, 1.00, 1.00),
    (25, 5.25, 3.50, 1.00, 1.00),
    (5, 6.25, 3.50, 1.00, 1.00),
    (17, 7.25, 3.50, 1.00, 1.00),
    (16, 8.25, 3.50, 1.00, 1.00),
    (54, 9.25, 3.50, 1.00, 1.00),
    (55, 10.25, 3.50, 1.00, 1.00),
    (56, 11.25, 3.50, 1.00, 1.00),
    (229, 12.25, 3.50, 1.25, 1.00),
    (82, 13.50, 3.50, 1.00, 1.00),
    (77, 14.50, 3.50, 1.00, 1.00),
    (224, 0.00, 4.50, 1.00, 1.00),
    (227, 2.00, 4.50, 1.00, 1.00),
    (226, 3.00, 4.50, 1.00, 1.00),
    (44, 4.00, 4.50, 4.50, 1.00),
    (230, 8.50, 4.50, 1.00, 1.00),
    (3, 9.50, 4.50, 1.00, 1.00),
    (0, 1.00, 4.50, 1.00, 1.00),
    (1, 10.50, 4.50, 1.00, 1.00),
    (228, 11.50, 4.50, 1.00, 1.00),
    (80, 12.50, 4.50, 1.00, 1.00),
    (81, 13.50, 4.50, 1.00, 1.00),
    (79, 14.50, 4.50, 1.00, 1.00),
];

// Product 617 selects a separate Japanese 65-control layout. Its Enter key has a
// top-left overhang, and the international control legends use readable labels.
const JAPANESE_MINI_POSITIONS: &[(PhysicalKeyPosition, &str, &str)] = &[
    (
        (53, 0.00, 0.00, 1.00, 1.00),
        "Half/Full",
        "Half-width / Full-width",
    ),
    ((30, 1.00, 0.00, 1.00, 1.00), "1", "1"),
    ((31, 2.00, 0.00, 1.00, 1.00), "2", "2"),
    ((32, 3.00, 0.00, 1.00, 1.00), "3", "3"),
    ((33, 4.00, 0.00, 1.00, 1.00), "4", "4"),
    ((34, 5.00, 0.00, 1.00, 1.00), "5", "5"),
    ((35, 6.00, 0.00, 1.00, 1.00), "6", "6"),
    ((36, 7.00, 0.00, 1.00, 1.00), "7", "7"),
    ((37, 8.00, 0.00, 1.00, 1.00), "8", "8"),
    ((38, 9.00, 0.00, 1.00, 1.00), "9", "9"),
    ((39, 10.00, 0.00, 1.00, 1.00), "0", "0"),
    ((45, 11.00, 0.00, 1.00, 1.00), "-", "-"),
    ((46, 12.00, 0.00, 1.00, 1.00), "^", "^"),
    ((137, 13.00, 0.00, 1.00, 1.00), "¥", "Yen"),
    ((42, 14.00, 0.00, 1.00, 1.00), "Bksp", "Backspace"),
    ((43, 0.00, 1.00, 1.50, 1.00), "Tab", "Tab"),
    ((20, 1.50, 1.00, 1.00, 1.00), "Q", "Q"),
    ((26, 2.50, 1.00, 1.00, 1.00), "W", "W"),
    ((8, 3.50, 1.00, 1.00, 1.00), "E", "E"),
    ((21, 4.50, 1.00, 1.00, 1.00), "R", "R"),
    ((23, 5.50, 1.00, 1.00, 1.00), "T", "T"),
    ((28, 6.50, 1.00, 1.00, 1.00), "Y", "Y"),
    ((24, 7.50, 1.00, 1.00, 1.00), "U", "U"),
    ((12, 8.50, 1.00, 1.00, 1.00), "I", "I"),
    ((18, 9.50, 1.00, 1.00, 1.00), "O", "O"),
    ((19, 10.50, 1.00, 1.00, 1.00), "P", "P"),
    ((47, 11.50, 1.00, 1.00, 1.00), "@", "@"),
    ((48, 12.50, 1.00, 1.00, 1.00), "[", "["),
    ((49, 12.75, 2.00, 1.00, 1.00), "]", "]"),
    ((57, 0.00, 2.00, 1.75, 1.00), "Caps", "Caps Lock"),
    ((4, 1.75, 2.00, 1.00, 1.00), "A", "A"),
    ((22, 2.75, 2.00, 1.00, 1.00), "S", "S"),
    ((7, 3.75, 2.00, 1.00, 1.00), "D", "D"),
    ((9, 4.75, 2.00, 1.00, 1.00), "F", "F"),
    ((10, 5.75, 2.00, 1.00, 1.00), "G", "G"),
    ((11, 6.75, 2.00, 1.00, 1.00), "H", "H"),
    ((13, 7.75, 2.00, 1.00, 1.00), "J", "J"),
    ((14, 8.75, 2.00, 1.00, 1.00), "K", "K"),
    ((15, 9.75, 2.00, 1.00, 1.00), "L", "L"),
    ((51, 10.75, 2.00, 1.00, 1.00), ";", ";"),
    ((52, 11.75, 2.00, 1.00, 1.00), ":", ":"),
    ((40, 13.75, 1.00, 1.25, 2.00), "Enter", "Enter"),
    ((225, 0.00, 3.00, 2.25, 1.00), "Shift", "Left Shift"),
    ((29, 2.25, 3.00, 1.00, 1.00), "Z", "Z"),
    ((27, 3.25, 3.00, 1.00, 1.00), "X", "X"),
    ((6, 4.25, 3.00, 1.00, 1.00), "C", "C"),
    ((25, 5.25, 3.00, 1.00, 1.00), "V", "V"),
    ((5, 6.25, 3.00, 1.00, 1.00), "B", "B"),
    ((17, 7.25, 3.00, 1.00, 1.00), "N", "N"),
    ((16, 8.25, 3.00, 1.00, 1.00), "M", "M"),
    ((54, 9.25, 3.00, 1.00, 1.00), ",", ","),
    ((55, 10.25, 3.00, 1.00, 1.00), ".", "."),
    ((56, 11.25, 3.00, 1.00, 1.00), "/", "/"),
    ((135, 12.25, 3.00, 1.00, 1.00), "\\", "Ro"),
    ((229, 13.25, 3.00, 1.75, 1.00), "Shift", "Right Shift"),
    ((224, 0.00, 4.00, 1.50, 1.00), "Ctrl", "Left Ctrl"),
    ((227, 1.50, 4.00, 1.00, 1.00), "Super", "Windows"),
    ((226, 2.50, 4.00, 1.50, 1.00), "Alt", "Left Alt"),
    ((139, 4.00, 4.00, 1.00, 1.00), "Muhen", "Muhenkan"),
    ((44, 5.00, 4.00, 3.50, 1.00), "Space", "Space"),
    ((138, 8.50, 4.00, 1.00, 1.00), "Henkan", "Henkan"),
    ((136, 9.50, 4.00, 1.00, 1.00), "Kana", "Katakana / Hiragana"),
    ((230, 10.50, 4.00, 1.50, 1.00), "Alt", "Right Alt"),
    ((0, 12.00, 4.00, 1.50, 1.00), "Fn", "Fn"),
    ((228, 13.50, 4.00, 1.50, 1.00), "Ctrl", "Right Ctrl"),
];

fn japanese_mini_geometry() -> Vec<LayoutKey> {
    JAPANESE_MINI_POSITIONS
        .iter()
        .map(|&((usage, x, y, width, height), label, name)| LayoutKey {
            #[cfg(feature = "keyboard-onboard-key-write-lab")]
            selector: None,
            usage,
            definition: KeyDefinition {
                code: razinux_core::synapse4::saved_keyboard_name(usage)
                    .map_or_else(|| format!("usb-keyboard-{usage}"), str::to_owned),
                name: name.into(),
                label: label.into(),
                x,
                y,
                width,
                height,
                top_overhang: (usage == 40).then_some(0.25),
            },
        })
        .collect()
}

// The original US Huntsman Mini uses a five-row, fifteen-key-wide layout.
const HUNTSMAN_MINI_POSITIONS: &[PhysicalKeyPosition] = &[
    (41, 0.00, 0.00, 1.00, 1.00),
    (30, 1.00, 0.00, 1.00, 1.00),
    (31, 2.00, 0.00, 1.00, 1.00),
    (32, 3.00, 0.00, 1.00, 1.00),
    (33, 4.00, 0.00, 1.00, 1.00),
    (34, 5.00, 0.00, 1.00, 1.00),
    (35, 6.00, 0.00, 1.00, 1.00),
    (36, 7.00, 0.00, 1.00, 1.00),
    (37, 8.00, 0.00, 1.00, 1.00),
    (38, 9.00, 0.00, 1.00, 1.00),
    (39, 10.00, 0.00, 1.00, 1.00),
    (45, 11.00, 0.00, 1.00, 1.00),
    (46, 12.00, 0.00, 1.00, 1.00),
    (42, 13.00, 0.00, 2.00, 1.00),
    (43, 0.00, 1.00, 1.50, 1.00),
    (20, 1.50, 1.00, 1.00, 1.00),
    (26, 2.50, 1.00, 1.00, 1.00),
    (8, 3.50, 1.00, 1.00, 1.00),
    (21, 4.50, 1.00, 1.00, 1.00),
    (23, 5.50, 1.00, 1.00, 1.00),
    (28, 6.50, 1.00, 1.00, 1.00),
    (24, 7.50, 1.00, 1.00, 1.00),
    (12, 8.50, 1.00, 1.00, 1.00),
    (18, 9.50, 1.00, 1.00, 1.00),
    (19, 10.50, 1.00, 1.00, 1.00),
    (47, 11.50, 1.00, 1.00, 1.00),
    (48, 12.50, 1.00, 1.00, 1.00),
    (49, 13.50, 1.00, 1.50, 1.00),
    (57, 0.00, 2.00, 1.75, 1.00),
    (4, 1.75, 2.00, 1.00, 1.00),
    (22, 2.75, 2.00, 1.00, 1.00),
    (7, 3.75, 2.00, 1.00, 1.00),
    (9, 4.75, 2.00, 1.00, 1.00),
    (10, 5.75, 2.00, 1.00, 1.00),
    (11, 6.75, 2.00, 1.00, 1.00),
    (13, 7.75, 2.00, 1.00, 1.00),
    (14, 8.75, 2.00, 1.00, 1.00),
    (15, 9.75, 2.00, 1.00, 1.00),
    (51, 10.75, 2.00, 1.00, 1.00),
    (52, 11.75, 2.00, 1.00, 1.00),
    (40, 12.75, 2.00, 2.25, 1.00),
    (225, 0.00, 3.00, 2.25, 1.00),
    (29, 2.25, 3.00, 1.00, 1.00),
    (27, 3.25, 3.00, 1.00, 1.00),
    (6, 4.25, 3.00, 1.00, 1.00),
    (25, 5.25, 3.00, 1.00, 1.00),
    (5, 6.25, 3.00, 1.00, 1.00),
    (17, 7.25, 3.00, 1.00, 1.00),
    (16, 8.25, 3.00, 1.00, 1.00),
    (54, 9.25, 3.00, 1.00, 1.00),
    (55, 10.25, 3.00, 1.00, 1.00),
    (56, 11.25, 3.00, 1.00, 1.00),
    (229, 12.25, 3.00, 2.75, 1.00),
    (224, 0.00, 4.00, 1.25, 1.00),
    (227, 1.25, 4.00, 1.25, 1.00),
    (226, 2.50, 4.00, 1.25, 1.00),
    (44, 3.75, 4.00, 6.25, 1.00),
    (230, 10.00, 4.00, 1.25, 1.00),
    (0, 11.25, 4.00, 1.25, 1.00),
    (101, 12.50, 4.00, 1.25, 1.00),
    (228, 13.75, 4.00, 1.25, 1.00),
];
const TURRET_POSITIONS: &[PhysicalKeyPosition] = &[
    (41, 0.00, 0.00, 1.00, 1.00),
    (58, 2.00, 0.00, 1.00, 1.00),
    (59, 3.00, 0.00, 1.00, 1.00),
    (60, 4.00, 0.00, 1.00, 1.00),
    (61, 5.00, 0.00, 1.00, 1.00),
    (62, 6.50, 0.00, 1.00, 1.00),
    (63, 7.50, 0.00, 1.00, 1.00),
    (64, 8.50, 0.00, 1.00, 1.00),
    (65, 9.50, 0.00, 1.00, 1.00),
    (66, 11.00, 0.00, 1.00, 1.00),
    (67, 12.00, 0.00, 1.00, 1.00),
    (68, 13.00, 0.00, 1.00, 1.00),
    (69, 14.00, 0.00, 1.00, 1.00),
    (70, 15.25, 0.00, 1.00, 1.00),
    (71, 16.25, 0.00, 1.00, 1.00),
    (72, 17.25, 0.00, 1.00, 1.00),
    (53, 0.00, 1.25, 1.00, 1.00),
    (30, 1.00, 1.25, 1.00, 1.00),
    (31, 2.00, 1.25, 1.00, 1.00),
    (32, 3.00, 1.25, 1.00, 1.00),
    (33, 4.00, 1.25, 1.00, 1.00),
    (34, 5.00, 1.25, 1.00, 1.00),
    (35, 6.00, 1.25, 1.00, 1.00),
    (36, 7.00, 1.25, 1.00, 1.00),
    (37, 8.00, 1.25, 1.00, 1.00),
    (38, 9.00, 1.25, 1.00, 1.00),
    (39, 10.00, 1.25, 1.00, 1.00),
    (45, 11.00, 1.25, 1.00, 1.00),
    (46, 12.00, 1.25, 1.00, 1.00),
    (42, 13.00, 1.25, 2.00, 1.00),
    (43, 0.00, 2.25, 1.50, 1.00),
    (20, 1.50, 2.25, 1.00, 1.00),
    (26, 2.50, 2.25, 1.00, 1.00),
    (8, 3.50, 2.25, 1.00, 1.00),
    (21, 4.50, 2.25, 1.00, 1.00),
    (23, 5.50, 2.25, 1.00, 1.00),
    (28, 6.50, 2.25, 1.00, 1.00),
    (24, 7.50, 2.25, 1.00, 1.00),
    (12, 8.50, 2.25, 1.00, 1.00),
    (18, 9.50, 2.25, 1.00, 1.00),
    (19, 10.50, 2.25, 1.00, 1.00),
    (47, 11.50, 2.25, 1.00, 1.00),
    (48, 12.50, 2.25, 1.00, 1.00),
    (49, 13.50, 2.25, 1.50, 1.00),
    (57, 0.00, 3.25, 1.75, 1.00),
    (4, 1.75, 3.25, 1.00, 1.00),
    (22, 2.75, 3.25, 1.00, 1.00),
    (7, 3.75, 3.25, 1.00, 1.00),
    (9, 4.75, 3.25, 1.00, 1.00),
    (10, 5.75, 3.25, 1.00, 1.00),
    (11, 6.75, 3.25, 1.00, 1.00),
    (13, 7.75, 3.25, 1.00, 1.00),
    (14, 8.75, 3.25, 1.00, 1.00),
    (15, 9.75, 3.25, 1.00, 1.00),
    (51, 10.75, 3.25, 1.00, 1.00),
    (52, 11.75, 3.25, 1.00, 1.00),
    (40, 12.75, 3.25, 2.25, 1.00),
    (225, 0.00, 4.25, 2.25, 1.00),
    (29, 2.25, 4.25, 1.00, 1.00),
    (27, 3.25, 4.25, 1.00, 1.00),
    (6, 4.25, 4.25, 1.00, 1.00),
    (25, 5.25, 4.25, 1.00, 1.00),
    (5, 6.25, 4.25, 1.00, 1.00),
    (17, 7.25, 4.25, 1.00, 1.00),
    (16, 8.25, 4.25, 1.00, 1.00),
    (54, 9.25, 4.25, 1.00, 1.00),
    (55, 10.25, 4.25, 1.00, 1.00),
    (56, 11.25, 4.25, 1.00, 1.00),
    (229, 12.25, 4.25, 2.75, 1.00),
    (224, 0.00, 5.25, 1.50, 1.00),
    (227, 1.50, 5.25, 1.00, 1.00),
    (226, 2.50, 5.25, 1.50, 1.00),
    (44, 4.00, 5.25, 6.00, 1.00),
    (230, 10.00, 5.25, 1.50, 1.00),
    (0, 11.50, 5.25, 1.00, 1.00),
    (101, 12.50, 5.25, 1.00, 1.00),
    (73, 15.25, 1.25, 1.00, 1.00),
    (74, 16.25, 1.25, 1.00, 1.00),
    (75, 17.25, 1.25, 1.00, 1.00),
    (76, 15.25, 2.25, 1.00, 1.00),
    (77, 16.25, 2.25, 1.00, 1.00),
    (78, 17.25, 2.25, 1.00, 1.00),
    (82, 16.25, 4.25, 1.00, 1.00),
    (80, 15.25, 5.25, 1.00, 1.00),
    (81, 16.25, 5.25, 1.00, 1.00),
    (79, 17.25, 5.25, 1.00, 1.00),
];

const MINI_POSITIONS: &[PhysicalKeyPosition] = &[
    (41, 0.0, 0.0, 1.0, 1.0),
    (30, 1.0, 0.0, 1.0, 1.0),
    (31, 2.0, 0.0, 1.0, 1.0),
    (32, 3.0, 0.0, 1.0, 1.0),
    (33, 4.0, 0.0, 1.0, 1.0),
    (34, 5.0, 0.0, 1.0, 1.0),
    (35, 6.0, 0.0, 1.0, 1.0),
    (36, 7.0, 0.0, 1.0, 1.0),
    (37, 8.0, 0.0, 1.0, 1.0),
    (38, 9.0, 0.0, 1.0, 1.0),
    (39, 10.0, 0.0, 1.0, 1.0),
    (45, 11.0, 0.0, 1.0, 1.0),
    (46, 12.0, 0.0, 1.0, 1.0),
    (42, 13.0, 0.0, 2.0, 1.0),
    (76, 15.0, 0.0, 1.0, 1.0),
    (43, 0.0, 1.0, 1.5, 1.0),
    (20, 1.5, 1.0, 1.0, 1.0),
    (26, 2.5, 1.0, 1.0, 1.0),
    (8, 3.5, 1.0, 1.0, 1.0),
    (21, 4.5, 1.0, 1.0, 1.0),
    (23, 5.5, 1.0, 1.0, 1.0),
    (28, 6.5, 1.0, 1.0, 1.0),
    (24, 7.5, 1.0, 1.0, 1.0),
    (12, 8.5, 1.0, 1.0, 1.0),
    (18, 9.5, 1.0, 1.0, 1.0),
    (19, 10.5, 1.0, 1.0, 1.0),
    (47, 11.5, 1.0, 1.0, 1.0),
    (48, 12.5, 1.0, 1.0, 1.0),
    (49, 13.5, 1.0, 1.5, 1.0),
    (75, 15.0, 1.0, 1.0, 1.0),
    (57, 0.0, 2.0, 1.75, 1.0),
    (4, 1.75, 2.0, 1.0, 1.0),
    (22, 2.75, 2.0, 1.0, 1.0),
    (7, 3.75, 2.0, 1.0, 1.0),
    (9, 4.75, 2.0, 1.0, 1.0),
    (10, 5.75, 2.0, 1.0, 1.0),
    (11, 6.75, 2.0, 1.0, 1.0),
    (13, 7.75, 2.0, 1.0, 1.0),
    (14, 8.75, 2.0, 1.0, 1.0),
    (15, 9.75, 2.0, 1.0, 1.0),
    (51, 10.75, 2.0, 1.0, 1.0),
    (52, 11.75, 2.0, 1.0, 1.0),
    (40, 12.75, 2.0, 2.25, 1.0),
    (78, 15.0, 2.0, 1.0, 1.0),
    (225, 0.0, 3.0, 2.25, 1.0),
    (29, 2.25, 3.0, 1.0, 1.0),
    (27, 3.25, 3.0, 1.0, 1.0),
    (6, 4.25, 3.0, 1.0, 1.0),
    (25, 5.25, 3.0, 1.0, 1.0),
    (5, 6.25, 3.0, 1.0, 1.0),
    (17, 7.25, 3.0, 1.0, 1.0),
    (16, 8.25, 3.0, 1.0, 1.0),
    (54, 9.25, 3.0, 1.0, 1.0),
    (55, 10.25, 3.0, 1.0, 1.0),
    (56, 11.25, 3.0, 1.0, 1.0),
    (229, 12.25, 3.0, 1.75, 1.0),
    (82, 14.0, 3.0, 1.0, 1.0),
    (73, 15.0, 3.0, 1.0, 1.0),
    (224, 0.0, 4.0, 1.25, 1.0),
    (227, 1.25, 4.0, 1.25, 1.0),
    (226, 2.5, 4.0, 1.25, 1.0),
    (44, 3.75, 4.0, 6.25, 1.0),
    (230, 10.0, 4.0, 1.0, 1.0),
    (0, 11.0, 4.0, 1.0, 1.0),
    (228, 12.0, 4.0, 1.0, 1.0),
    (80, 13.0, 4.0, 1.0, 1.0),
    (81, 14.0, 4.0, 1.0, 1.0),
    (79, 15.0, 4.0, 1.0, 1.0),
];

const COMPACT_POSITIONS: &[PhysicalKeyPosition] = &[
    (41, 0.0, 0.0, 1.0, 1.0),
    (58, 1.25, 0.0, 1.0, 1.0),
    (59, 2.25, 0.0, 1.0, 1.0),
    (60, 3.25, 0.0, 1.0, 1.0),
    (61, 4.25, 0.0, 1.0, 1.0),
    (62, 5.5, 0.0, 1.0, 1.0),
    (63, 6.5, 0.0, 1.0, 1.0),
    (64, 7.5, 0.0, 1.0, 1.0),
    (65, 8.5, 0.0, 1.0, 1.0),
    (66, 9.75, 0.0, 1.0, 1.0),
    (67, 10.75, 0.0, 1.0, 1.0),
    (68, 11.75, 0.0, 1.0, 1.0),
    (69, 12.75, 0.0, 1.0, 1.0),
    (53, 0.0, 1.25, 1.0, 1.0),
    (30, 1.0, 1.25, 1.0, 1.0),
    (31, 2.0, 1.25, 1.0, 1.0),
    (32, 3.0, 1.25, 1.0, 1.0),
    (33, 4.0, 1.25, 1.0, 1.0),
    (34, 5.0, 1.25, 1.0, 1.0),
    (35, 6.0, 1.25, 1.0, 1.0),
    (36, 7.0, 1.25, 1.0, 1.0),
    (37, 8.0, 1.25, 1.0, 1.0),
    (38, 9.0, 1.25, 1.0, 1.0),
    (39, 10.0, 1.25, 1.0, 1.0),
    (45, 11.0, 1.25, 1.0, 1.0),
    (46, 12.0, 1.25, 1.0, 1.0),
    (42, 13.0, 1.25, 2.0, 1.0),
    (76, 15.0, 1.25, 1.0, 1.0),
    (43, 0.0, 2.25, 1.5, 1.0),
    (20, 1.5, 2.25, 1.0, 1.0),
    (26, 2.5, 2.25, 1.0, 1.0),
    (8, 3.5, 2.25, 1.0, 1.0),
    (21, 4.5, 2.25, 1.0, 1.0),
    (23, 5.5, 2.25, 1.0, 1.0),
    (28, 6.5, 2.25, 1.0, 1.0),
    (24, 7.5, 2.25, 1.0, 1.0),
    (12, 8.5, 2.25, 1.0, 1.0),
    (18, 9.5, 2.25, 1.0, 1.0),
    (19, 10.5, 2.25, 1.0, 1.0),
    (47, 11.5, 2.25, 1.0, 1.0),
    (48, 12.5, 2.25, 1.0, 1.0),
    (49, 13.5, 2.25, 1.5, 1.0),
    (75, 15.0, 2.25, 1.0, 1.0),
    (57, 0.0, 3.25, 1.75, 1.0),
    (4, 1.75, 3.25, 1.0, 1.0),
    (22, 2.75, 3.25, 1.0, 1.0),
    (7, 3.75, 3.25, 1.0, 1.0),
    (9, 4.75, 3.25, 1.0, 1.0),
    (10, 5.75, 3.25, 1.0, 1.0),
    (11, 6.75, 3.25, 1.0, 1.0),
    (13, 7.75, 3.25, 1.0, 1.0),
    (14, 8.75, 3.25, 1.0, 1.0),
    (15, 9.75, 3.25, 1.0, 1.0),
    (51, 10.75, 3.25, 1.0, 1.0),
    (52, 11.75, 3.25, 1.0, 1.0),
    (40, 12.75, 3.25, 2.25, 1.0),
    (78, 15.0, 3.25, 1.0, 1.0),
    (225, 0.0, 4.25, 2.25, 1.0),
    (29, 2.25, 4.25, 1.0, 1.0),
    (27, 3.25, 4.25, 1.0, 1.0),
    (6, 4.25, 4.25, 1.0, 1.0),
    (25, 5.25, 4.25, 1.0, 1.0),
    (5, 6.25, 4.25, 1.0, 1.0),
    (17, 7.25, 4.25, 1.0, 1.0),
    (16, 8.25, 4.25, 1.0, 1.0),
    (54, 9.25, 4.25, 1.0, 1.0),
    (55, 10.25, 4.25, 1.0, 1.0),
    (56, 11.25, 4.25, 1.0, 1.0),
    (229, 12.25, 4.25, 1.75, 1.0),
    (82, 14.0, 4.25, 1.0, 1.0),
    (73, 15.0, 4.25, 1.0, 1.0),
    (224, 0.0, 5.25, 1.25, 1.0),
    (227, 1.25, 5.25, 1.25, 1.0),
    (226, 2.5, 5.25, 1.25, 1.0),
    (44, 3.75, 5.25, 6.25, 1.0),
    (230, 10.0, 5.25, 1.0, 1.0),
    (0, 11.0, 5.25, 1.0, 1.0),
    (228, 12.0, 5.25, 1.0, 1.0),
    (80, 13.0, 5.25, 1.0, 1.0),
    (81, 14.0, 5.25, 1.0, 1.0),
    (79, 15.0, 5.25, 1.0, 1.0),
];

// Rows use key units. Unmapped ordinary keys keep their physical positions.
// The pinned selector tables omit the dedicated buttons and the Fn key.
#[rustfmt::skip]
const TOP_ROWS: &[Row] = &[
    row(0., 0., &[key(41, "Esc").named("Escape")]),
    row(2., 0., &[key(58, "F1"), key(59, "F2"), key(60, "F3"), key(61, "F4")]),
    row(6.5, 0., &[key(62, "F5"), key(63, "F6"), key(64, "F7"), key(65, "F8")]),
    row(11., 0., &[key(66, "F9"), key(67, "F10"), key(68, "F11"), key(69, "F12")]),
    row(15.25, 0., &[
        key(70, "PrtSc").named("Print Screen"), key(71, "ScrLk").named("Scroll Lock"),
        key(72, "Pause"),
    ]),
    row(0., 1.25, &[
        key(53, "`"), key(30, "1"), key(31, "2"), key(32, "3"), key(33, "4"), key(34, "5"),
        key(35, "6"), key(36, "7"), key(37, "8"), key(38, "9"), key(39, "0"), key(45, "-"),
        key(46, "="), key(42, "Backspace").wide(2.),
    ]),
];

#[rustfmt::skip]
const BOTTOM_ROWS: &[Row] = &[
    row(0., 5.25, &[
        key(224, "Ctrl").named("Left Ctrl").wide(1.25),
        key(227, "Super").named("Left Super").wide(1.25),
        key(226, "Alt").named("Left Alt").wide(1.25),
        key(44, "").named("Space").wide(6.25),
        key(230, "Alt").named("Right Alt").wide(1.25),
    ]),
    row(12.5, 5.25, &[
        key(101, "Menu").wide(1.25), key(228, "Ctrl").named("Right Ctrl").wide(1.25),
    ]),
    row(15.25, 1.25, &[
        key(73, "Ins").named("Insert"), key(74, "Home"), key(75, "PgUp").named("Page Up"),
    ]),
    row(15.25, 2.25, &[
        key(76, "Del").named("Delete"), key(77, "End"), key(78, "PgDn").named("Page Down"),
    ]),
    row(16.25, 4.25, &[key(82, "Up").named("Up Arrow")]),
    row(15.25, 5.25, &[
        key(80, "Left").named("Left Arrow"), key(81, "Down").named("Down Arrow"),
        key(79, "Right").named("Right Arrow"),
    ]),
    row(18.5, 1.25, &[
        key(83, "Num").named("Num Lock"), key(84, "/").named("Numpad Divide"),
        key(85, "*").named("Numpad Multiply"), key(86, "-").named("Numpad Minus"),
    ]),
    row(18.5, 2.25, &[
        key(95, "7").named("Numpad 7"), key(96, "8").named("Numpad 8"),
        key(97, "9").named("Numpad 9"), key(87, "+").named("Numpad Plus").tall(),
    ]),
    row(18.5, 3.25, &[
        key(92, "4").named("Numpad 4"), key(93, "5").named("Numpad 5"),
        key(94, "6").named("Numpad 6"),
    ]),
    row(18.5, 4.25, &[
        key(89, "1").named("Numpad 1"), key(90, "2").named("Numpad 2"),
        key(91, "3").named("Numpad 3"), key(88, "Enter").named("Numpad Enter").tall(),
    ]),
    row(18.5, 5.25, &[
        key(98, "0").named("Numpad 0").wide(2.), key(99, ".").named("Numpad Decimal"),
    ]),
];

#[rustfmt::skip]
const ANSI_TYPING_ROWS: &[Row] = &[
    row(0., 2.25, &[
        key(43, "Tab").wide(1.5), key(20, "Q"), key(26, "W"), key(8, "E"), key(21, "R"),
        key(23, "T"), key(28, "Y"), key(24, "U"), key(12, "I"), key(18, "O"), key(19, "P"),
        key(47, "["), key(48, "]"), key(49, "\\").wide(1.5),
    ]),
    row(0., 3.25, &[
        key(57, "Caps").named("Caps Lock").wide(1.75), key(4, "A"), key(22, "S"),
        key(7, "D"), key(9, "F"), key(10, "G"), key(11, "H"), key(13, "J"), key(14, "K"),
        key(15, "L"), key(51, ";"), key(52, "'"), key(40, "Enter").wide(2.25),
    ]),
    row(0., 4.25, &[
        key(225, "Shift").named("Left Shift").wide(2.25), key(29, "Z"), key(27, "X"),
        key(6, "C"), key(25, "V"), key(5, "B"), key(17, "N"), key(16, "M"), key(54, ","),
        key(55, "."), key(56, "/"), key(229, "Shift").named("Right Shift").wide(2.75),
    ]),
];

#[rustfmt::skip]
#[cfg(feature = "keyboard-onboard-key-write-lab")]
const ISO_TYPING_ROWS: &[Row] = &[
    row(0., 2.25, &[
        key(43, "Tab").wide(1.5), key(20, "Q"), key(26, "W"), key(8, "E"), key(21, "R"),
        key(23, "T"), key(28, "Y"), key(24, "U"), key(12, "I"), key(18, "O"), key(19, "P"),
        key(47, "["), key(48, "]"),
    ]),
    row(13.75, 2.25, &[key(40, "Enter").wide(1.25).tall().overhang(0.25)]),
    row(0., 3.25, &[
        key(57, "Caps").named("Caps Lock").wide(1.75), key(4, "A"), key(22, "S"),
        key(7, "D"), key(9, "F"), key(10, "G"), key(11, "H"), key(13, "J"), key(14, "K"),
        key(15, "L"), key(51, ";"), key(52, "'"), key(50, "#"),
    ]),
    row(0., 4.25, &[
        key(225, "Shift").named("Left Shift").wide(1.25), key(100, "\\"), key(29, "Z"), key(27, "X"),
        key(6, "C"), key(25, "V"), key(5, "B"), key(17, "N"), key(16, "M"), key(54, ","),
        key(55, "."), key(56, "/"), key(229, "Shift").named("Right Shift").wide(2.75),
    ]),
];

#[cfg(all(test, feature = "keyboard-onboard-key-write-lab"))]
mod tests {
    use super::*;
    use crate::ui::{keyboard, theme};
    use eframe::egui::{Pos2, Rect};
    use razinux_core::ipc::keyboard_slot::KeyboardModel;

    #[test]
    fn us_models_fit_the_keys_stage_and_keep_unobserved_keys_read_only() {
        for (model, maps_f12) in [
            (KeyboardModel::BlackWidowV4, true),
            (KeyboardModel::HuntsmanV3Pro, false),
        ] {
            let keys = observed_geometry(
                model.key_catalogue(US_ENGLISH).unwrap().keys,
                Position::Ansi,
            );
            let f12 = keys.iter().find(|key| key.usage == 69).unwrap();
            assert_eq!(f12.selector.is_some(), maps_f12);
            let definitions: Vec<_> = keys.into_iter().map(|key| key.definition).collect();
            let stage = Rect::from_min_size(Pos2::ZERO, theme::keyboard::EDITOR_ART.into());
            let layout = keyboard::layout(&definitions, stage).unwrap();

            for key in &layout.keys {
                assert!(stage.expand(0.01).contains_rect(key.rect), "{}", key.code);
                assert!(
                    layout
                        .keys
                        .iter()
                        .filter(|other| other.code != key.code)
                        .all(|other| !key.rect.intersects(other.rect)),
                    "{}",
                    key.code
                );
            }
            let keypad_enter = layout
                .keys
                .iter()
                .find(|key| key.code == "KEY_NUMPAD_ENTER")
                .unwrap();
            let enter = layout
                .keys
                .iter()
                .find(|key| key.code == "KEY_ENTER")
                .unwrap();
            assert!(keypad_enter.rect.height() > 2. * enter.rect.height());
        }
    }
}

#[test]
fn saved_digital_geometry_matches_each_measured_layout() {
    use razinux_core::workspace::DigitalKeyboardModel;
    use std::collections::BTreeSet;

    for model in [
        DigitalKeyboardModel::BlackWidowV3,
        DigitalKeyboardModel::BlackWidowV3MiniHyperSpeed,
        DigitalKeyboardModel::BlackWidowV3Pro,
        DigitalKeyboardModel::BlackWidowV4X,
        DigitalKeyboardModel::DeathStalkerV2,
        DigitalKeyboardModel::BlackWidowV475,
        DigitalKeyboardModel::HuntsmanV2Tenkeyless,
        DigitalKeyboardModel::HuntsmanV2,
        DigitalKeyboardModel::OrnataV3,
        DigitalKeyboardModel::DeathStalkerV2Pro,
        DigitalKeyboardModel::DeathStalkerV2ProTenkeyless,
        DigitalKeyboardModel::OrnataV3Tenkeyless,
        DigitalKeyboardModel::BlackWidowChroma,
        DigitalKeyboardModel::BlackWidowTeChroma,
        DigitalKeyboardModel::HuntsmanElite,
        DigitalKeyboardModel::Huntsman,
        DigitalKeyboardModel::BlackWidowElite,
        DigitalKeyboardModel::HuntsmanTournamentEdition,
        DigitalKeyboardModel::OrnataV2,
        DigitalKeyboardModel::CynosaV2,
        DigitalKeyboardModel::BlackWidowChromaOverwatch,
        DigitalKeyboardModel::BlackWidowXChroma,
        DigitalKeyboardModel::OrnataChroma,
        DigitalKeyboardModel::BlackWidowChromaV2,
        DigitalKeyboardModel::CynosaChroma,
        DigitalKeyboardModel::CynosaChromaPro,
        DigitalKeyboardModel::BlackWidowEssential,
        DigitalKeyboardModel::CynosaLite,
        DigitalKeyboardModel::BlackWidow,
        DigitalKeyboardModel::BlackWidowXTenkeyless,
        DigitalKeyboardModel::HuntsmanEssential,
        DigitalKeyboardModel::PokemonPikachuBacklit,
        DigitalKeyboardModel::OrnataV3XProduct660,
        DigitalKeyboardModel::OrnataV3Product673,
        DigitalKeyboardModel::OrnataV3XProduct674,
        DigitalKeyboardModel::HuntsmanV3XTenkeyless,
        DigitalKeyboardModel::BlackWidowV3Tenkeyless,
        DigitalKeyboardModel::BlackWidowLite,
        DigitalKeyboardModel::ProType,
        DigitalKeyboardModel::TurretXboxOne,
        DigitalKeyboardModel::TurretGearsOfWar5,
        DigitalKeyboardModel::HuntsmanMini,
        DigitalKeyboardModel::HuntsmanMiniJapanese,
        DigitalKeyboardModel::ProTypeUltra,
        DigitalKeyboardModel::CynosaPro,
        DigitalKeyboardModel::BlackWidowV4MiniHyperSpeed,
        DigitalKeyboardModel::Joro,
    ] {
        let keys = saved_digital_geometry(model);
        let editable: BTreeSet<_> = keys
            .iter()
            .filter(|key| model.input_usages().contains(&key.usage))
            .map(|key| key.usage)
            .collect();
        assert_eq!(editable, model.input_usages().iter().copied().collect());
        for (index, key) in keys.iter().enumerate() {
            let a = &key.definition;
            assert!(a.width > 0. && a.height > 0.);
            for other in &keys[index + 1..] {
                let b = &other.definition;
                assert!(
                    (a.x + a.width).min(b.x + b.width) <= a.x.max(b.x)
                        || (a.y + a.height).min(b.y + b.height) <= a.y.max(b.y),
                    "{} overlaps {}",
                    a.name,
                    b.name
                );
            }
        }
    }
}
