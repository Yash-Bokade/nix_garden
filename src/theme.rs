//! Colors for the garden. Change them here (a config file can fill this
//! struct in Phase 7).

use ratatui::style::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    pub bark: Color,
    pub soil: Color,
    /// One leaf color per profile, in the order profiles appear.
    pub palette: Vec<Color>,
    /// Canopy color of the selected tree.
    pub highlight: Color,
    pub accent: Color,
    pub dim: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bark: Color::Rgb(139, 94, 60),
            soil: Color::Rgb(101, 67, 33),
            palette: vec![
                Color::Rgb(76, 175, 80),   // green
                Color::Rgb(38, 166, 154),  // teal
                Color::Rgb(156, 204, 101), // olive
                Color::Rgb(255, 183, 77),  // amber
            ],
            highlight: Color::Rgb(238, 255, 65),
            accent: Color::Rgb(129, 212, 250),
            dim: Color::DarkGray,
        }
    }
}

impl Theme {
    pub fn leaf(&self, profile_index: usize) -> Color {
        self.palette[profile_index % self.palette.len()]
    }
}
