//! Native gestures for the otherwise undecorated desktop viewport.
//! Border presses are routed before widgets, so they cannot also drag the title
//! bar or activate a control. No overlay covers the window's content.
use eframe::egui::{
    self, CursorIcon, Event, PointerButton, Rect, ResizeDirection, ViewportCommand,
};
use razinux_gui::ui::theme::shell;

fn direction(bounds: Rect, pos: egui::Pos2) -> Option<ResizeDirection> {
    if !bounds.is_finite() || !pos.is_finite() || !bounds.contains(pos) {
        return None;
    }
    let side = |value: f32, low: f32, high: f32, reach: f32| {
        if value - low < reach {
            -1
        } else if high - value < reach {
            1
        } else {
            0
        }
    };
    let edge_x = side(pos.x, bounds.left(), bounds.right(), shell::RESIZE_EDGE);
    let edge_y = side(pos.y, bounds.top(), bounds.bottom(), shell::RESIZE_EDGE);
    if edge_x == 0 && edge_y == 0 {
        return None;
    }
    let corner_x = side(pos.x, bounds.left(), bounds.right(), shell::RESIZE_CORNER);
    let corner_y = side(pos.y, bounds.top(), bounds.bottom(), shell::RESIZE_CORNER);
    let (x, y) = if corner_x != 0 && corner_y != 0 {
        (corner_x, corner_y)
    } else {
        (edge_x, edge_y)
    };
    match (x, y) {
        (-1, -1) => Some(ResizeDirection::NorthWest),
        (-1, 0) => Some(ResizeDirection::West),
        (-1, 1) => Some(ResizeDirection::SouthWest),
        (0, -1) => Some(ResizeDirection::North),
        (0, 1) => Some(ResizeDirection::South),
        (1, -1) => Some(ResizeDirection::NorthEast),
        (1, 0) => Some(ResizeDirection::East),
        (1, 1) => Some(ResizeDirection::SouthEast),
        _ => None,
    }
}
fn available(viewport: &egui::ViewportInfo) -> bool {
    !viewport.maximized.unwrap_or(false) && !viewport.fullscreen.unwrap_or(false)
}
pub(super) fn raw_input_hook(ctx: &egui::Context, input: &mut egui::RawInput) {
    if input.viewport_id != egui::ViewportId::ROOT
        || !input
            .viewports
            .get(&input.viewport_id)
            .is_some_and(available)
    {
        return;
    }
    let bounds = input.screen_rect.unwrap_or_else(|| ctx.viewport_rect());
    input.events.retain(|event| {
        if let Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            ..
        } = event
            && let Some(direction) = direction(bounds, *pos)
        {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
            return false;
        }
        true
    });
}
pub(super) fn finish_frame(ctx: &egui::Context) {
    if ctx.viewport_id() != egui::ViewportId::ROOT {
        return;
    }
    let bounds = ctx.viewport_rect();
    let hovered = ctx.input(|i| {
        available(i.viewport())
            .then(|| i.pointer.hover_pos())
            .flatten()
            .and_then(|pos| direction(bounds, pos))
    });
    if let Some(direction) = hovered {
        let cursor = match direction {
            ResizeDirection::North => CursorIcon::ResizeNorth,
            ResizeDirection::South => CursorIcon::ResizeSouth,
            ResizeDirection::West => CursorIcon::ResizeWest,
            ResizeDirection::East => CursorIcon::ResizeEast,
            ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
            ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
            ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
            ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        };
        ctx.set_cursor_icon(cursor);
    }
}
#[cfg(test)]
mod tests;
