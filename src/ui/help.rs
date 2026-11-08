//! Help modal and navigation cheatsheet.

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use crate::app::App;

pub fn render_help(f: &mut Frame, app: &App, area: Rect) {
    let help_lines = vec![
        Line::from(vec![
            Span::styled("PRATEEQ-TUI CHEATSHEET & NAVIGATION GUIDE", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("GLOBAL KEYBINDINGS:", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• Tab / Shift+Tab: ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::raw("Cycle active tabs forward / backward"),
        ]),
        Line::from(vec![
            Span::styled("• 1, 2, 3, 4, 5, 6: ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::raw("Jump directly to Overview (1), Projects (2), Architecture (3), AI Twin (4), Arcade (5), Help (6)"),
        ]),
        Line::from(vec![
            Span::styled("• j / k or Down / Up: ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::raw("Navigate project list / scroll long case studies"),
        ]),
        Line::from(vec![
            Span::styled("• Enter: ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::raw("Submit prompt in AI Twin chat view"),
        ]),
        Line::from(vec![
            Span::styled("• Space: ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::raw("Start / Pause Snake game in Arcade tab"),
        ]),
        Line::from(vec![
            Span::styled("• ? : ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::raw("Toggle this Help screen"),
        ]),
        Line::from(vec![
            Span::styled("• q or Ctrl+C: ", Style::default().fg(app.theme.accent_danger).add_modifier(Modifier::BOLD)),
            Span::raw("Quit the local TUI or cleanly disconnect your SSH session"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("ZERO-TRUST SECURITY SANDBOX NOTICE:", Style::default().fg(app.theme.accent_warning).add_modifier(Modifier::BOLD)),
        ]),
        Line::from("This SSH session is running inside a dedicated in-memory virtual terminal powered by russh in pure safe Rust."),
        Line::from("No POSIX shell (/bin/sh, /bin/bash) is accessible or executed. Sessions are bound to 5-minute inactivity timeouts."),
    ];

    let help_widget = Paragraph::new(help_lines)
        .block(
            Block::default()
                .title(" [06] Help & Systems Cheatsheet ")
                .title_style(app.theme.title_style())
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(true)),
        )
        .wrap(Wrap { trim: true });
    f.render_widget(help_widget, area);
}
