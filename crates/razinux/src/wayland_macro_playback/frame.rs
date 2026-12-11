use razinux_platform::input_output::{OutputEvent, RelativeAxis};
use std::{collections::BTreeSet, io};

pub(super) const KEYBOARD: u32 = 1;
pub(super) const POINTER: u32 = 2;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Edge {
    pub code: u32,
    pub button: bool,
    pub down: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Action {
    Edge(Edge),
    Motion,
    Scroll,
}

#[derive(Default)]
pub(super) struct Frame {
    pub actions: Vec<Action>,
    pub motion: [i32; 2],
    pub scroll: [i32; 2],
    pub scope: u32,
}

impl Frame {
    pub(super) fn from_linux(events: &[OutputEvent]) -> io::Result<Self> {
        let mut frame = Self::default();
        let mut edges = BTreeSet::new();
        let mut wheel = [0i64; 2];
        let mut hi_res = [None, None];
        let mut motion = [0i64; 2];
        let mut relative_positions = [None, None];
        for &event in events {
            match event {
                OutputEvent::KeyDown(code) | OutputEvent::KeyUp(code) => {
                    let code = u32::from(code.code());
                    let button = match code {
                        0x110..=0x117 => true,
                        0x100..=0x15f | 0x220..=0x223 | 0x2c0..=0x2ff => {
                            return Err(invalid(
                                "Wayland macro playback supports keyboard and mouse button events",
                            ));
                        }
                        _ => false,
                    };
                    if !edges.insert(code) {
                        return Err(invalid(
                            "Wayland cannot deliver two edges for the same key in one report",
                        ));
                    }
                    frame.scope |= if button { POINTER } else { KEYBOARD };
                    frame.actions.push(Action::Edge(Edge {
                        code,
                        button,
                        down: matches!(event, OutputEvent::KeyDown(_)),
                    }));
                }
                OutputEvent::Relative(axis, value) => {
                    frame.scope |= POINTER;
                    let is_motion = matches!(axis, RelativeAxis::X | RelativeAxis::Y);
                    let position = &mut relative_positions[usize::from(!is_motion)];
                    if let Some(position) = *position {
                        if position + 1 != frame.actions.len() {
                            return Err(invalid(
                                "Relative input crosses another action in the same Wayland report",
                            ));
                        }
                    } else {
                        *position = Some(frame.actions.len());
                        frame.actions.push(if is_motion {
                            Action::Motion
                        } else {
                            Action::Scroll
                        });
                    }
                    let value = i64::from(value);
                    match axis {
                        RelativeAxis::X => motion[0] += value,
                        RelativeAxis::Y => motion[1] += value,
                        RelativeAxis::HWheel => wheel[0] += value,
                        RelativeAxis::Wheel => wheel[1] += value,
                        RelativeAxis::HWheelHighResolution => *hi_res[0].get_or_insert(0) += value,
                        RelativeAxis::WheelHighResolution => *hi_res[1].get_or_insert(0) += value,
                    }
                }
            }
        }
        for axis in 0..2 {
            // EIS uses v120 scroll. Linux can include a high-resolution sample
            // and its legacy detent in the same report. Count that motion once.
            let scroll = hi_res[axis].unwrap_or(wheel[axis] * 120);
            let scroll = if axis == 1 { -scroll } else { scroll };
            frame.scroll[axis] = i32::try_from(scroll)
                .map_err(|_| invalid("Wayland scroll is outside the supported range"))?;
            if motion[axis].unsigned_abs() > 1 << 24 {
                return Err(invalid(
                    "Wayland pointer motion is outside the exact relative range",
                ));
            }
            frame.motion[axis] = motion[axis] as i32;
        }
        Ok(frame)
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_platform::input_output::LinuxKeyCode;

    #[test]
    fn combines_legacy_and_v120_without_doubling_a_detent() {
        use OutputEvent::Relative;
        use RelativeAxis::*;
        let frame = Frame::from_linux(&[
            Relative(Wheel, 1),
            Relative(WheelHighResolution, 40),
            Relative(WheelHighResolution, 80),
            Relative(HWheel, -2),
        ])
        .unwrap();
        assert_eq!(frame.scroll, [-240, -120]);
        assert_eq!(frame.scope, POINTER);
    }

    #[test]
    fn rejects_collapsed_edges_and_non_mouse_buttons_before_playback() {
        let left = LinuxKeyCode::new(0x110).unwrap();
        let gamepad = LinuxKeyCode::new(0x130).unwrap();
        assert!(
            Frame::from_linux(&[OutputEvent::KeyDown(left), OutputEvent::KeyUp(left)]).is_err()
        );
        assert!(Frame::from_linux(&[OutputEvent::KeyDown(gamepad)]).is_err());
    }

    #[test]
    fn preserves_motion_before_a_click_and_rejects_split_motion() {
        let left = LinuxKeyCode::new(0x110).unwrap();
        let x = OutputEvent::Relative(RelativeAxis::X, 6);
        let y = OutputEvent::Relative(RelativeAxis::Y, -3);
        let press = OutputEvent::KeyDown(left);
        let frame = Frame::from_linux(&[x, y, press]).unwrap();
        assert_eq!(frame.motion, [6, -3]);
        assert_eq!(
            frame.actions,
            [
                Action::Motion,
                Action::Edge(Edge {
                    code: 0x110,
                    button: true,
                    down: true,
                })
            ]
        );
        assert!(Frame::from_linux(&[x, press, y]).is_err());
    }
}
