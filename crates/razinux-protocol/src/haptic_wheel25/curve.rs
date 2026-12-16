use super::{Direction, Error, Generator, Metadata, Table};

const CUSTOM_ORDER: u8 = 6;
const SUBDIVISIONS: usize = 50;
const SAMPLE_COUNT: usize = 2 * SUBDIVISIONS + 1;
const CANVAS_WIDTH: f64 = 520.0;
const CANVAS_HEIGHT: f64 = 330.0;
const SIMPLIFICATION_TOLERANCE: f64 = 0.2;
const VELOCITY: [[f32; 2]; 3] = [[-720.0, 1.0], [0.0, 1.0], [720.0, 1.0]];

/// One direction of a custom wheel mode, in the saved profile's canvas units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve {
    pub steps: u8,
    pub tension: u8,
    /// Left endpoint, left handle, midpoint, right handle, right endpoint.
    pub coordinates: [[f64; 2]; 5],
}

impl Curve {
    fn project(self) -> Result<Direction, Error> {
        if !(8..=96).contains(&self.steps)
            || self.tension > 100
            || self.coordinates.iter().any(|&[x, y]| {
                !(0.0..=CANVAS_WIDTH).contains(&x) || !(0.0..=CANVAS_HEIGHT).contains(&y)
            })
        {
            return Err(Error::Value);
        }

        Ok(Direction {
            steps: self.steps,
            tension: self.tension,
            coordinates: self.coordinates.map(|[x, y]| {
                [
                    (x / 5.2).round() as u8,
                    (y / 3.3 - 100.0).abs().round() as u8,
                ]
            }),
        })
    }
}

/// The settings and tables for the custom preset in the pinned software reference.
#[derive(Debug, PartialEq)]
pub struct CompiledCustomMode {
    metadata: Metadata,
    generator: Generator,
    clockwise: Vec<[f32; 2]>,
    counter_clockwise: Vec<[f32; 2]>,
}

impl CompiledCustomMode {
    /// Compiles both saved directions. Linking is persisted in the metadata.
    pub fn compile(up: Curve, down: Curve, linked: bool) -> Result<Self, Error> {
        let up = up.project()?;
        let down = down.project()?;
        let (clockwise, clockwise_index) = compile_direction(&up);
        let (counter_clockwise, counter_clockwise_index) = compile_direction(&down);
        Ok(Self {
            metadata: Metadata {
                order: CUSTOM_ORDER,
                enabled: true,
                linked,
                up,
                down,
            },
            generator: Generator {
                enabled: true,
                alternate_current: 1,
                angles: [0.0, clockwise_index, 0.0, counter_clockwise_index],
                // Each directional table contains at most SAMPLE_COUNT entries.
                points: [
                    clockwise.len() as u16,
                    counter_clockwise.len() as u16,
                    VELOCITY.len() as u16,
                ],
            },
            clockwise,
            counter_clockwise,
        })
    }

    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub fn generator(&self) -> &Generator {
        &self.generator
    }

    pub fn table(&self, table: Table) -> &[[f32; 2]] {
        match table {
            Table::Clockwise => &self.clockwise,
            Table::CounterClockwise => &self.counter_clockwise,
            Table::Velocity => &VELOCITY,
        }
    }
}

fn compile_direction(direction: &Direction) -> (Vec<[f32; 2]>, f32) {
    let curve = simplify(&sample(direction.coordinates));
    let degrees_per_step = 360.0 / f64::from(direction.steps);
    let current = 0.2 * f64::from(direction.tension) / 100.0;
    let angle = |x| (degrees_per_step * (x / 100.0)) as f32;
    let mut peak = curve[0];
    let mut table = Vec::with_capacity(curve.len());
    for [x, y] in curve {
        if y > peak[1] {
            peak = [x, y];
        }
        table.push([angle(x), (current * (y / 100.0)) as f32]);
    }
    (table, angle(peak[0]))
}

fn sample(coordinates: [[u8; 2]; 5]) -> [[f64; 2]; SAMPLE_COUNT] {
    let [left, left_handle, middle, right_handle, right] =
        coordinates.map(|point| point.map(f64::from));
    let mut samples = [[0.0; 2]; SAMPLE_COUNT];
    let (first, second) = samples.split_at_mut(SUBDIVISIONS + 1);
    for (i, point) in first.iter_mut().enumerate() {
        *point = quadratic(left, left_handle, middle, i);
    }
    // Both arcs are evaluated from the outside so the rounding at the wire is reproducible.
    for (i, point) in second.iter_mut().rev().enumerate() {
        *point = quadratic(right, right_handle, middle, i);
    }
    samples
}

fn quadratic(start: [f64; 2], handle: [f64; 2], end: [f64; 2], i: usize) -> [f64; 2] {
    let t = i as f64 / SUBDIVISIONS as f64;
    let remaining = 1.0 - t;
    std::array::from_fn(|axis| {
        remaining * remaining * start[axis] + 2.0 * remaining * t * handle[axis] + t * t * end[axis]
    })
}

fn simplify(samples: &[[f64; 2]; SAMPLE_COUNT]) -> Vec<[f64; 2]> {
    let mut retained = vec![samples[0]];
    let mut start = 0;
    let mut end = 1;
    let last = samples.len() - 1;
    while end < last {
        let [x, y] = samples[start];
        let [end_x, end_y] = samples[end];
        let slope = (end_y - y) / (end_x - x);
        let offset = y - slope * x;
        // Test the candidate too. A vertical or coincident chord produces a non-finite error.
        let fits = samples[start + 1..=end]
            .iter()
            .all(|&[x, y]| (x * slope + offset - y).abs() <= SIMPLIFICATION_TOLERANCE);
        if fits {
            end += 1;
        } else {
            start = end - 1;
            retained.push(samples[start]);
            end = start + 2;
        }
    }
    retained.push(samples[last]);
    retained
}
