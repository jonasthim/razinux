use super::{SavedDynamicSensitivity, SensitivityCurveMode, SensitivityCurvePoint};
use serde_json::Number;

impl Default for SavedDynamicSensitivity {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: SensitivityCurveMode::Classic,
            template: Some(SensitivityCurveMode::Classic),
            points: Vec::new(),
            samples: Vec::new(),
        }
    }
}

impl SavedDynamicSensitivity {
    pub const ANCHORS: usize = 5;
    pub const MAX_SPEED: f64 = 280.0;
    pub const MIN_SPACING: f64 = 2.0;
    pub const GAIN: std::ops::RangeInclusive<f64> = 0.1..=6.0;

    pub fn control_points(&self) -> Option<[[f64; 2]; Self::ANCHORS]> {
        let points: &[SensitivityCurvePoint; Self::ANCHORS] =
            self.points.as_slice().try_into().ok()?;
        let mut coordinates = [[0.0; 2]; Self::ANCHORS];
        for (pair, point) in coordinates.iter_mut().zip(points) {
            *pair = [point.x.as_f64()?, point.y.as_f64()?];
        }
        Some(coordinates)
    }

    pub fn choose_mode(&mut self, mode: SensitivityCurveMode) {
        self.mode = mode;
        if mode == SensitivityCurveMode::Custom && self.samples.is_empty() {
            let recovered = self.control_points();
            let template = self.template.unwrap_or(SensitivityCurveMode::Classic);
            if let Some(points) = recovered {
                self.set_curve(template, points);
            } else if !self.choose_template(template) {
                self.choose_template(SensitivityCurveMode::Classic);
            }
        }
    }

    pub fn choose_template(&mut self, template: SensitivityCurveMode) -> bool {
        use SensitivityCurveMode::{Classic, Custom, Jump, Natural};
        let points = match template {
            Classic => [[0., 1.], [20., 1.1], [40., 1.2], [70., 1.35], [100., 1.5]],
            Natural => [[0., 1.], [11., 1.45], [20., 1.5], [35., 1.5], [100., 1.5]],
            Jump => [[0., 1.], [9., 1.], [21., 1.5], [24., 1.5], [100., 1.5]],
            Custom => return false,
        };
        self.set_curve(template, points)
    }

    pub fn set_custom_points(&mut self, points: [[f64; 2]; Self::ANCHORS]) -> bool {
        self.set_curve(SensitivityCurveMode::Custom, points)
    }

    fn set_curve(
        &mut self,
        template: SensitivityCurveMode,
        points: [[f64; 2]; Self::ANCHORS],
    ) -> bool {
        if points[0][0] != 0.0
            || !points
                .iter()
                .all(|[x, y]| (0.0..=Self::MAX_SPEED).contains(x) && Self::GAIN.contains(y))
            || !points
                .windows(2)
                .all(|pair| pair[1][0] - pair[0][0] >= Self::MIN_SPACING)
        {
            return false;
        }
        self.samples = sampled_curve(points);
        self.points = points
            .into_iter()
            .map(|[x, y]| SensitivityCurvePoint {
                x: Number::from_f64(x).expect("validated point speed"),
                y: Number::from_f64(y).expect("validated point multiplier"),
            })
            .collect();
        self.mode = SensitivityCurveMode::Custom;
        self.template = Some(template);
        true
    }
}

type Points = [[f64; 2]; SavedDynamicSensitivity::ANCHORS];
const SEGMENTS: usize = SavedDynamicSensitivity::ANCHORS - 1;

fn sampled_curve(points: Points) -> Vec<Number> {
    let widths: [f64; SEGMENTS] = std::array::from_fn(|i| points[i + 1][0] - points[i][0]);
    let slopes: [f64; SEGMENTS] =
        std::array::from_fn(|i| (points[i + 1][1] - points[i][1]) / widths[i]);
    let direction = |value: f64| i8::from(value > 0.0) - i8::from(value < 0.0);
    let endpoint = |width: f64, next_width: f64, slope: f64, next_slope: f64| {
        let tangent =
            ((2.0 * width + next_width) * slope - width * next_slope) / (width + next_width);
        if direction(tangent) != direction(slope) {
            0.0
        } else if direction(slope) != direction(next_slope) && tangent.abs() > 3.0 * slope.abs() {
            3.0 * slope
        } else {
            tangent
        }
    };
    let last = SEGMENTS - 1;
    let mut tangent = [0.; SavedDynamicSensitivity::ANCHORS];
    tangent[0] = endpoint(widths[0], widths[1], slopes[0], slopes[1]);
    tangent[SEGMENTS] = endpoint(
        widths[last],
        widths[last - 1],
        slopes[last],
        slopes[last - 1],
    );
    for i in 1..SEGMENTS {
        let (left, right) = (slopes[i - 1], slopes[i]);
        if left.abs() >= f64::EPSILON
            && right.abs() >= f64::EPSILON
            && direction(left) == direction(right)
        {
            let w_left = 2.0 * widths[i] + widths[i - 1];
            let w_right = widths[i] + 2.0 * widths[i - 1];
            tangent[i] = (w_left + w_right) / (w_left / left + w_right / right);
        }
    }

    let mut segment = 0;
    let mut dense = (0..1000)
        .map(|i| {
            let speed = f64::from(i) * points[SEGMENTS][0] / 999.0;
            while segment < last && speed >= points[segment + 1][0] {
                segment += 1;
            }
            let h = widths[segment];
            let y = points[segment][1];
            let next_y = points[segment + 1][1];
            let left = tangent[segment];
            let right = tangent[segment + 1];
            let quadratic = (3.0 * (next_y - y) / h - 2.0 * left - right) / h;
            let cubic = (2.0 * (y - next_y) / h + left + right) / (h * h);
            let offset = speed - points[segment][0];
            (
                speed.round(),
                y + offset * (left + offset * (quadratic + offset * cubic)),
            )
        })
        .peekable();
    let mut previous = 0.0_f64;
    (1..=250)
        .map(|i| {
            let speed = f64::from(i);
            while dense.peek().is_some_and(|(rounded, _)| *rounded < speed) {
                dense.next();
            }
            if let Some(&(rounded, gain)) = dense.peek()
                && rounded == speed
            {
                previous = gain;
            }
            Number::from_f64(previous.max(*SavedDynamicSensitivity::GAIN.start()))
                .expect("finite sample")
        })
        .collect()
}
