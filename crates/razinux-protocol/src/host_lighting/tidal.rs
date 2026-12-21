//! Shared native-measured Tidal palette, angular projection and wave phases.
use super::{colour_gradient, draw_colour};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TidalDirection {
    Inward,
    Outward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TidalColours {
    Fixed([[u8; 3]; 2]),
    Random,
}

impl TidalColours {
    fn palette(self, state: &mut u32, cycle: i32) -> Vec<[u8; 3]> {
        const OFF: [u8; 3] = [0; 3];
        let (first, second, stops) = match self {
            Self::Fixed([first, second]) => (first, second, [10, 25, 60, 75]),
            Self::Random => (draw_colour(state), draw_colour(state), [15, 30, 65, 70]),
        };
        colour_gradient(
            cycle as usize,
            &[
                (0, OFF),
                (stops[0], OFF),
                (stops[1], first),
                (40, OFF),
                (stops[2], OFF),
                (stops[3], second),
                (90, OFF),
                (100, OFF),
            ],
        )
    }
}

pub(crate) struct TidalWave {
    cycle: i32,
    offsets: Vec<f64>,
    direction: TidalDirection,
    colours: TidalColours,
    positions: [i32; 3],
    state: u32,
    palettes: [Vec<[u8; 3]>; 3],
}

impl TidalWave {
    /// Original fixed Quick Effect controls (160 degrees, speed 10, width
    /// 100%, 25 Hz). The centre is the effective logical matrix coordinate
    /// after the reference's LED spacing conversion.
    pub(crate) fn new(
        rows: u8,
        columns: u8,
        centre: [u8; 2],
        pixels: &[[u8; 2]],
        colours: TidalColours,
        direction: TidalDirection,
    ) -> Self {
        let [centre_row, centre_col] = centre;
        let angle = 160.0_f64.to_radians() as f32;
        let span_x = f32::from(centre_col.max(columns - centre_col));
        let span_y = f32::from(centre_row.max(rows - centre_row));
        // The native setup truncates the signed projected extents before
        // summing their absolute values. Single precision division can then
        // produce a cycle of 124 or 125 ticks, depending on the layout.
        let magnitude =
            ((angle.cos() * span_x) as i32).abs() + ((angle.sin() * span_y) as i32).abs();
        let magnitude = magnitude.max(1) as f32;
        let speed = (20.0_f32 / 100.0 * magnitude) / 25.0;
        let cycle = (magnitude / speed) as i32;
        let horizontal = f64::from(angle.cos() * cycle as f32);
        let vertical = f64::from(angle.sin() * cycle as f32);
        let width = f64::from(cycle);
        let offsets = pixels
            .iter()
            .map(|&[row, col]| {
                let projected = ((f64::from(col) - f64::from(centre_col)) / f64::from(columns)
                    * horizontal
                    + (f64::from(row) - f64::from(centre_row)) / f64::from(rows) * vertical)
                    .abs();
                match direction {
                    TidalDirection::Inward => width - projected,
                    TidalDirection::Outward => projected,
                }
            })
            .collect();
        let mut state = 0;
        let palettes = std::array::from_fn(|_| colours.palette(&mut state, cycle));
        Self {
            cycle,
            offsets,
            direction,
            colours,
            positions: [0, -cycle, -2 * cycle],
            state,
            palettes,
        }
    }

    pub(crate) fn cycle(&self) -> usize {
        self.cycle as usize
    }

    /// Advance the phases in order. When recycling a phase, the engine uses
    /// positions already advanced on this tick and those still waiting.
    pub(crate) fn advance(&mut self) {
        for wave in 0..self.positions.len() {
            self.positions[wave] += 1;
            if self.positions[wave] > 2 * self.cycle {
                self.positions[wave] = self.positions.into_iter().min().unwrap() - self.cycle;
                if matches!(self.colours, TidalColours::Random) {
                    self.palettes[wave] = self.colours.palette(&mut self.state, self.cycle);
                }
            }
        }
    }

    pub(crate) fn colour(&self, pixel: usize) -> [u8; 3] {
        let width = f64::from(self.cycle);
        let offset = self.offsets[pixel];
        self.positions
            .iter()
            .zip(&self.palettes)
            .find_map(|(&position, palette)| {
                let age = f64::from(position) - offset;
                if age <= 0.0 || age > width {
                    return None;
                }
                let index = match self.direction {
                    TidalDirection::Inward => width - age,
                    TidalDirection::Outward => age - 1.0,
                };
                Some(palette[index as usize])
            })
            .unwrap_or([0; 3])
    }
}
