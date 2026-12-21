//! Native-measured Tidal frames for the four multi-column mouse mat layouts.
use super::frame::FrameLayout;
use crate::host_lighting::{StartupBlend, blend_rgb, tidal::TidalWave};

pub use crate::host_lighting::tidal::{TidalColours, TidalDirection};

pub struct TidalRenderer {
    layout: FrameLayout,
    wave: TidalWave,
    startup: StartupBlend,
    initial_frame: bool,
}

impl TidalRenderer {
    /// The reference's Tidal Quick Effect is available on these four mats.
    /// The pinned manifest LED spacing converts the supplied matrix centre
    /// from the engine's 40-unit reference grid to logical pixels.
    pub fn for_catalogue_product(
        product: u16,
        colours: TidalColours,
        direction: TidalDirection,
    ) -> Option<Self> {
        let layout = FrameLayout::for_catalogue_product(product)?;
        let (led_width, led_height) = match product {
            3072 | 3076 => (100, 60),
            3077 => (210, 170),
            3080 => (40, 40),
            _ => return None,
        };
        let (rows, columns) = layout.logical_dimensions();
        let centre = [
            (u16::from(rows / 2) * 40 / led_height) as u8,
            (u16::from(columns / 2) * 40 / led_width) as u8,
        ];
        let wave = TidalWave::new(
            rows,
            columns,
            centre,
            layout.output_to_logical(),
            colours,
            direction,
        );
        Some(Self {
            layout,
            wave,
            startup: StartupBlend::default(),
            initial_frame: true,
        })
    }

    pub fn cycle_ticks(&self) -> usize {
        self.wave.cycle()
    }

    pub fn next_output(&mut self) -> Vec<[u8; 3]> {
        if self.initial_frame {
            self.initial_frame = false;
            return vec![[0; 3]; self.layout.output_columns()];
        }
        self.wave.advance();
        let opacity = self.startup.next_opacity();
        (0..self.layout.output_columns())
            .map(|pixel| blend_rgb(self.wave.colour(pixel), opacity))
            .collect()
    }
}
