//! Device-ordered uniform Basic engine frames for the recovered mouse mat layouts.
use super::frame::FrameLayout;
use crate::host_lighting::{StartupBlend, blend_rgb, spectrum_palette};

pub use crate::host_lighting::BreathingColours;

/// These effects use the same colour at every output position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniformEffect {
    Static([u8; 3]),
    Breathing(BreathingColours),
    Spectrum,
}

impl UniformEffect {
    fn palette(&mut self) -> Vec<[u8; 3]> {
        match self {
            Self::Static(colour) => vec![*colour],
            Self::Breathing(colours) => colours.cycle(),
            Self::Spectrum => spectrum_palette(),
        }
    }
}

/// The renderer advances at 25 Hz. Start a new instance when activating an
/// effect, then retain it for successive frames so palette and startup state
/// continue across cycles. It has no USB authority of its own.
pub struct UniformRenderer {
    layout: FrameLayout,
    effect: UniformEffect,
    palette: Vec<[u8; 3]>,
    next_index: usize,
    startup: StartupBlend,
    initial_frame: bool,
}

impl UniformRenderer {
    pub fn new(layout: FrameLayout, mut effect: UniformEffect) -> Self {
        let palette = effect.palette();
        Self {
            layout,
            effect,
            palette,
            next_index: 0,
            startup: StartupBlend::default(),
            initial_frame: true,
        }
    }

    /// The first frame is black. Every subsequent call advances one effect
    /// tick and returns a row of device-ordered RGB pixels.
    pub fn next_output(&mut self) -> Vec<[u8; 3]> {
        let colour = if self.initial_frame {
            self.initial_frame = false;
            [0; 3]
        } else {
            let colour = self.palette[self.next_index];
            self.next_index += 1;
            if self.next_index == self.palette.len() {
                self.next_index = 0;
                if matches!(
                    self.effect,
                    UniformEffect::Breathing(BreathingColours::Random { .. })
                ) {
                    self.palette = self.effect.palette();
                }
            }
            blend_rgb(colour, self.startup.next_opacity())
        };
        vec![colour; self.layout.output_columns()]
    }
}
