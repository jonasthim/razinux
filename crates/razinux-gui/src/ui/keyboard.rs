//! Keyboard geometry and selection gestures depend only on advertised key metadata.
use super::theme::metrics as m;
use eframe::egui::{Pos2, Rect, Vec2};
use razinux_core::device::KeyDefinition;
use std::collections::BTreeSet;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    Empty,
    InvalidGeometry,
    DuplicateCode,
}
#[derive(Debug, Clone)]
pub struct KeyRect {
    pub code: String,
    pub name: String,
    pub label: String,
    pub rect: Rect,
    pub top_overhang: Option<Rect>,
}
#[derive(Debug, Clone)]
pub struct KeyboardLayout {
    pub case: Rect,
    pub scale: f32,
    pub keys: Vec<KeyRect>,
}
pub fn layout(keys: &[KeyDefinition], bounds: Rect) -> Result<KeyboardLayout, LayoutError> {
    if keys.is_empty() {
        return Err(LayoutError::Empty);
    }
    if !bounds.min.is_finite()
        || !bounds.max.is_finite()
        || bounds.width() <= 0.
        || bounds.height() <= 0.
    {
        return Err(LayoutError::InvalidGeometry);
    }
    let mut seen = BTreeSet::new();
    let mut extent = Vec2::ZERO;
    for key in keys {
        if key.code.trim().is_empty()
            || !key.x.is_finite()
            || !key.y.is_finite()
            || !key.width.is_finite()
            || !key.height.is_finite()
            || key.x < 0.
            || key.y < 0.
            || key.width * m::KEY_UNIT <= m::KEY_GAP
            || key.height * m::KEY_UNIT <= m::KEY_GAP
            || key.top_overhang.is_some_and(|width| {
                !width.is_finite() || width <= 0. || width > key.x || key.height <= 1.
            })
        {
            return Err(LayoutError::InvalidGeometry);
        }
        if !seen.insert(&key.code) {
            return Err(LayoutError::DuplicateCode);
        }
        extent.x = extent.x.max(key.x + key.width);
        extent.y = extent.y.max(key.y + key.height);
    }
    let size = extent * m::KEY_UNIT - Vec2::splat(m::KEY_GAP) + Vec2::splat(m::KEYBOARD_INSET * 2.);
    if !size.is_finite() || size.x <= 0. || size.y <= 0. {
        return Err(LayoutError::InvalidGeometry);
    }
    let scale = (bounds.width() / size.x).min(bounds.height() / size.y);
    if !scale.is_finite() || scale <= 0. {
        return Err(LayoutError::InvalidGeometry);
    }
    let case = Rect::from_center_size(bounds.center(), size * scale);
    let keys = keys
        .iter()
        .map(|key| {
            let rect = Rect::from_min_size(
                case.min
                    + (Vec2::splat(m::KEYBOARD_INSET) + Vec2::new(key.x, key.y) * m::KEY_UNIT)
                        * scale,
                (Vec2::new(key.width, key.height) * m::KEY_UNIT - Vec2::splat(m::KEY_GAP)) * scale,
            );
            KeyRect {
                code: key.code.clone(),
                name: key.name.clone(),
                label: key.label.clone(),
                rect,
                top_overhang: key.top_overhang.map(|width| {
                    Rect::from_min_max(
                        rect.left_top() - Vec2::new(width * m::KEY_UNIT * scale, 0.),
                        rect.left_top() + Vec2::new(0., (m::KEY_UNIT - m::KEY_GAP) * scale),
                    )
                }),
            }
        })
        .collect();
    Ok(KeyboardLayout { case, scale, keys })
}
pub struct SelectionStroke {
    pub add: bool,
    last: Pos2,
    seen: BTreeSet<String>,
}
impl SelectionStroke {
    pub fn begin(
        layout: &KeyboardLayout,
        position: Pos2,
        selected: &BTreeSet<String>,
    ) -> Option<Self> {
        let key = layout.keys.iter().find(|key| {
            key.rect.contains(position)
                || key.top_overhang.is_some_and(|rect| rect.contains(position))
        })?;
        Some(Self {
            add: !selected.contains(&key.code),
            last: position,
            seen: BTreeSet::new(),
        })
    }
    pub fn sweep(&mut self, layout: &KeyboardLayout, to: Pos2) -> BTreeSet<String> {
        let mut keys = BTreeSet::new();
        for key in &layout.keys {
            let crossed = segment_intersects(self.last, to, key.rect)
                || key
                    .top_overhang
                    .is_some_and(|rect| segment_intersects(self.last, to, rect));
            if crossed && self.seen.insert(key.code.clone()) {
                keys.insert(key.code.clone());
            }
        }
        if to.is_finite() {
            self.last = to
        }
        keys
    }
}
fn segment_intersects(a: Pos2, b: Pos2, rect: Rect) -> bool {
    if !a.is_finite() || !b.is_finite() {
        return false;
    }
    let delta = b - a;
    let mut low = 0f32;
    let mut high = 1f32;
    for (start, d, min, max) in [
        (a.x, delta.x, rect.left(), rect.right()),
        (a.y, delta.y, rect.top(), rect.bottom()),
    ] {
        if d == 0. {
            if start < min || start > max {
                return false;
            }
        } else {
            let t1 = (min - start) / d;
            let t2 = (max - start) / d;
            low = low.max(t1.min(t2));
            high = high.min(t1.max(t2));
            if low > high {
                return false;
            }
        }
    }
    true
}
