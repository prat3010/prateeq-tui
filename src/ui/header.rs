//! Top navigation header with tab selectors and live connectivity badge.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::app::{ActiveTab, App};

pub fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(22), // Brand badge
            Constraint::Min(40),    // Tabs
            Constraint::Length(28), // Telemetry & status
        ])
        .split(area);

    // 1. Brand Badge
    let brand = Paragraph::new(Line::from(vec![
        Span::styled(" PRATEEQ", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
        Span::styled("-TUI ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
        Span::styled("v1.0", Style::default().fg(app.theme.text_muted)),
    ]))
    .block(Block::default().borders(Borders::BOTTOM).border_style(app.theme.border_style(false)));
    f.render_widget(brand, chunks[0]);

    // 2. Tabs
    let tab_items = [
        (ActiveTab::Overview, "1:Overview"),
        (ActiveTab::Projects, "2:Projects"),
        (ActiveTab::Architecture, "3:Architecture"),
        (ActiveTab::AiTwin, "4:AI Twin"),
        (ActiveTab::Arcade, "5:Arcade"),
        (ActiveTab::Help, "6:Help"),
    ];

    let mut tab_spans = Vec::new();
    for (tab, label) in tab_items {
        let is_active = app.active_tab == tab;
        if is_active {
            tab_spans.push(Span::styled(
                format!(" [{}] ", label),
                app.theme.tab_active_style(),
            ));
        } else {
            tab_spans.push(Span::styled(
                format!("  {}  ", label),
                app.theme.tab_inactive_style(),
            ));
        }
    }

    let tabs = Paragraph::new(Line::from(tab_spans))
        .block(Block::default().borders(Borders::BOTTOM).border_style(app.theme.border_style(false)));
    f.render_widget(tabs, chunks[1]);

    // 3. Status badge & latency
    let status_span = if app.is_offline {
        Span::styled("● OFFLINE ", Style::default().fg(app.theme.accent_warning).add_modifier(Modifier::BOLD))
    } else {
        let ping_str = app.latency_ms.map(|ms| format!("{}ms", ms)).unwrap_or_else(|| "--ms".to_string());
        Span::styled(format!("● LIVE ({}) ", ping_str), Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD))
    };

    let status_widget = Paragraph::new(Line::from(vec![
        status_span,
        Span::styled("ASHBURN VPS", Style::default().fg(app.theme.text_muted)),
    ]))
    .alignment(ratatui::layout::Alignment::Right)
    .block(Block::default().borders(Borders::BOTTOM).border_style(app.theme.border_style(false)));
    f.render_widget(status_widget, chunks[2]);
}
