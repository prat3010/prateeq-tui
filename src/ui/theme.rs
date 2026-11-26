//! Visual theme tokens and color palettes for prateeq-tui.

use ratatui::style::{Color, Modifier, Style};

pub struct Theme {
    #[allow(dead_code)]
    pub bg: Color,
    #[allow(dead_code)]
    pub surface: Color,
    #[allow(dead_code)]
    pub surface_elevated: Color,
    pub border: Color,
    pub border_focus: Color,
    pub text: Color,
    pub text_muted: Color,
    pub accent_primary: Color,   // Cyberpunk Emerald Green
    pub accent_secondary: Color, // Cyan / Azure
    pub accent_warning: Color,   // Amber
    pub accent_danger: Color,    // Neon Red
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bg: Color::Reset,
            surface: Color::Rgb(15, 20, 25),
            surface_elevated: Color::Rgb(25, 32, 40),
            border: Color::Rgb(45, 55, 72),
            border_focus: Color::Rgb(0, 255, 170), // Emerald Glow
            text: Color::Rgb(240, 245, 250),
            text_muted: Color::Rgb(120, 135, 150),
            accent_primary: Color::Rgb(0, 255, 170),   // Green
            accent_secondary: Color::Rgb(56, 189, 248), // Cyan
            accent_warning: Color::Rgb(251, 191, 36),  // Amber
            accent_danger: Color::Rgb(244, 63, 94),    // Rose/Red
        }
    }
}

impl Theme {
    pub fn title_style(&self) -> Style {
        Style::default()
            .fg(self.accent_primary)
            .add_modifier(Modifier::BOLD)
    }

    pub fn tab_active_style(&self) -> Style {
        Style::default()
            .fg(Color::Rgb(10, 15, 20))
            .bg(self.accent_primary)
            .add_modifier(Modifier::BOLD)
    }

    pub fn tab_inactive_style(&self) -> Style {
        Style::default().fg(self.text_muted)
    }

    pub fn border_style(&self, focused: bool) -> Style {
        if focused {
            Style::default().fg(self.border_focus)
        } else {
            Style::default().fg(self.border)
        }
    }

    pub fn badge_style(&self, bg: Color) -> Style {
        Style::default()
            .bg(bg)
            .fg(Color::Rgb(10, 15, 20))
            .add_modifier(Modifier::BOLD)
    }
}
