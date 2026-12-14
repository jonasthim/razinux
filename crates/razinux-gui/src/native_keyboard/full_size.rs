//! Key positions for the original Razinux full-size keyboard drawing.

use super::LayoutKey;
use razinux_core::{device::KeyDefinition, ipc::keyboard_slot::CatalogueKey};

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
pub(super) enum Position {
    Ansi,
    Iso(IsoLegends),
}

#[derive(Clone, Copy)]
pub(super) enum IsoLegends {
    English,
    German,
    French,
    Nordic,
    Turkish,
}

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

pub(super) fn geometry(catalogue: &[CatalogueKey], position: Position) -> Vec<LayoutKey> {
    let typing_rows = match position {
        Position::Ansi => ANSI_TYPING_ROWS,
        Position::Iso(_) => ISO_TYPING_ROWS,
    };
    let mut keys = Vec::new();
    for row in TOP_ROWS.iter().chain(typing_rows).chain(BOTTOM_ROWS) {
        let mut x = row.x;
        for cap in row.caps {
            let input = catalogue.iter().find(|key| key.default_usage == cap.usage);
            let glyph = match position {
                Position::Ansi => None,
                Position::Iso(legends) => legends.glyph(cap.usage),
            };
            keys.push(LayoutKey {
                selector: input.map(|key| key.selector),
                usage: cap.usage,
                definition: KeyDefinition {
                    code: input.map_or_else(
                        || format!("usb-keyboard-{}", cap.usage),
                        |key| key.input_id.to_owned(),
                    ),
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

#[cfg(test)]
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
            let keys = geometry(
                model.key_catalogue(super::super::US_ENGLISH).unwrap().keys,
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

#[cfg(test)]
#[test]
fn huntsman_uk_enter_and_iso_keys_match_the_reported_catalogue() {
    use crate::{
        native_keyboard::{KeyboardEdition, KeyboardModel, Layout, UK_ENGLISH},
        ui::{keyboard, theme},
    };
    use eframe::egui::{Pos2, Rect};
    use std::{collections::BTreeSet, num::NonZeroU8};

    let slot = NonZeroU8::new(3).unwrap();
    let bundle = Layout::catalogue(KeyboardModel::HuntsmanV3Pro, slot).unwrap();
    let edition = |keyboard_layout| KeyboardEdition {
        keyboard_layout,
        edition: 9,
        firmware_id: 42,
    };
    let map = bundle.key_map(Some(edition(UK_ENGLISH))).unwrap();
    assert!(bundle.key_map(Some(edition(15))).is_none());
    assert!(
        Layout::catalogue(KeyboardModel::BlackWidowV4, slot)
            .unwrap()
            .key_map(Some(edition(UK_ENGLISH)))
            .is_none()
    );

    let keys = map.geometry;
    assert!(keys.iter().all(|key| key.usage != 49));
    for (usage, selector) in [(50, 42), (40, 43), (100, 45)] {
        assert_eq!(
            keys.iter().find(|key| key.usage == usage).unwrap().selector,
            Some(selector)
        );
    }
    let definitions: Vec<_> = keys.iter().map(|key| key.definition.clone()).collect();
    let stage = Rect::from_min_size(Pos2::ZERO, theme::keyboard::EDITOR_ART.into());
    let layout = keyboard::layout(&definitions, stage).unwrap();
    let enter = layout
        .keys
        .iter()
        .find(|key| key.code == "KEY_ENTER")
        .unwrap();
    let wing = enter.top_overhang.unwrap();
    assert!(stage.contains_rect(wing));
    assert!(
        layout
            .keys
            .iter()
            .filter(|key| key.code != enter.code)
            .all(|key| { !key.rect.intersects(wing) && !key.rect.intersects(enter.rect) })
    );
    let mut stroke =
        keyboard::SelectionStroke::begin(&layout, wing.center(), &BTreeSet::new()).unwrap();
    assert_eq!(
        stroke.sweep(&layout, wing.center()),
        [enter.code.clone()].into()
    );
}

#[cfg(test)]
#[test]
fn huntsman_iso_editions_change_legends_without_changing_key_positions() {
    use crate::native_keyboard::{
        FRENCH, GERMAN, KeyboardEdition, KeyboardModel, Layout, NORDIC, TURKISH, UK_ENGLISH,
    };

    let slot = std::num::NonZeroU8::new(3).unwrap();
    let configured = Layout::catalogue(KeyboardModel::HuntsmanV3Pro, slot).unwrap();
    let report = |keyboard_layout| {
        Some(KeyboardEdition {
            keyboard_layout,
            edition: 0,
            firmware_id: 0,
        })
    };
    let reference = configured.key_map(report(UK_ENGLISH)).unwrap();
    let blackwidow = Layout::catalogue(KeyboardModel::BlackWidowV4, slot).unwrap();
    for (edition, labels) in [
        (GERMAN, [(28, "Z"), (29, "Y"), (51, "Ö")]),
        (FRENCH, [(4, "Q"), (20, "A"), (30, "&")]),
        (NORDIC, [(47, "Å"), (51, "Ö/Ø"), (52, "Ä/Æ")]),
        (TURKISH, [(47, "Ğ"), (52, "İ"), (55, "Ç")]),
    ] {
        let map = configured.key_map(report(edition)).unwrap();
        assert_eq!(map.selectors, reference.selectors);
        assert_eq!(map.geometry.len(), reference.geometry.len());
        assert!(blackwidow.key_map(report(edition)).is_none());
        for (key, original) in map.geometry.iter().zip(reference.geometry) {
            assert_eq!(key.usage, original.usage);
            assert_eq!(key.selector, original.selector);
            assert_eq!(key.definition.code, original.definition.code);
            assert_eq!(key.definition.x, original.definition.x);
            assert_eq!(key.definition.y, original.definition.y);
            assert_eq!(key.definition.width, original.definition.width);
            assert_eq!(key.definition.height, original.definition.height);
            assert_eq!(
                key.definition.top_overhang,
                original.definition.top_overhang
            );
        }
        for (usage, label) in labels {
            let key = map.geometry.iter().find(|key| key.usage == usage).unwrap();
            assert_eq!(key.definition.label, label);
            assert!(key.selector.is_some());
        }
    }
}
