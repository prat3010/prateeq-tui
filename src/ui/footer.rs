//! Bottom status line and keybinding navigation hints.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::app::App;

pub fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(50),    // Keybindings hints
            Constraint::Length(25), // Session info
        ])
        .split(area);

    let hints = Paragraph::new(Line::from(vec![
        Span::styled(" <Tab/1-6> ", app.theme.badge_style(app.theme.accent_secondary)),
        Span::raw(" Switch  "),
        Span::styled(" <j/k/↑/↓> ", app.theme.badge_style(app.theme.accent_secondary)),
        Span::raw(" Scroll  "),
        Span::styled(" <?> ", app.theme.badge_style(app.theme.accent_secondary)),
        Span::raw(" Help  "),
        Span::styled(" <q> ", app.theme.badge_style(app.theme.accent_danger)),
        Span::raw(" Disconnect"),
    ]))
    .block(Block::default().borders(Borders::TOP).border_style(app.theme.border_style(false)));
    f.render_widget(hints, chunks[0]);

    let session_str = if app.is_ssh_session {
        format!("SSH: guest@{} ", app.client_ip.as_deref().unwrap_or("remote"))
    } else {
        "LOCAL: terminal ".to_string()
    };

    let session_info = Paragraph::new(Line::from(vec![
        Span::styled(session_str, Style::default().fg(app.theme.text_muted)),
    ]))
    .alignment(ratatui::layout::Alignment::Right)
    .block(Block::default().borders(Borders::TOP).border_style(app.theme.border_style(false)));
    f.render_widget(session_info, chunks[1]);
}
