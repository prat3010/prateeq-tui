//! Projects Explorer View with split-pane inspector and OSC 8 terminal hyperlinks.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};
use crate::app::App;

/// Formats an OSC 8 terminal hyperlink string for clickable URLs in modern terminal emulators.
pub fn osc8_link(url: &str, label: &str) -> String {
    format!("\x1b]8;;{}\x1b\\{}\x1b]8;;\x1b\\", url, label)
}

pub fn render_projects(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(32), // Project list
            Constraint::Percentage(68), // Selected project detail
        ])
        .split(area);

    // Left pane: Project items
    let items: Vec<ListItem> = app
        .projects
        .iter()
        .enumerate()
        .map(|(i, proj)| {
            let is_selected = i == app.selected_project_idx;
            let style = if is_selected {
                Style::default()
                    .fg(Color::Rgb(10, 15, 20))
                    .bg(app.theme.accent_primary)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(app.theme.text)
            };

            let marker = if is_selected { "▶ " } else { "  " };
            ListItem::new(Line::from(vec![
                Span::styled(marker, style),
                Span::styled(&proj.title, style),
            ]))
        })
        .collect();

    let list_widget = List::new(items)
        .block(
            Block::default()
                .title(" [Projects List] (j/k to select) ")
                .title_style(app.theme.title_style())
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(true)),
        );
    f.render_widget(list_widget, chunks[0]);

    // Right pane: Project details
    if let Some(selected) = app.projects.get(app.selected_project_idx) {
        let mut detail_lines = vec![
            Line::from(vec![
                Span::styled(
                    &selected.title,
                    Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
        ];

        if let Some(desc) = &selected.description {
            detail_lines.push(Line::from(vec![
                Span::styled("OVERVIEW:", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
            ]));
            detail_lines.push(Line::from(desc.as_str()));
            detail_lines.push(Line::from(""));
        }

        if let Some(metrics) = &selected.metrics {
            detail_lines.push(Line::from(vec![
                Span::styled("KEY METRICS: ", Style::default().fg(app.theme.accent_warning).add_modifier(Modifier::BOLD)),
                Span::styled(metrics.as_str(), Style::default().fg(app.theme.text)),
            ]));
            detail_lines.push(Line::from(""));
        }

        if let Some(stack) = &selected.tech_stack {
            let mut stack_spans = vec![
                Span::styled("TECH STACK: ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            ];
            for tech in stack {
                stack_spans.push(Span::styled(
                    format!("[{}] ", tech),
                    Style::default().fg(app.theme.accent_secondary),
                ));
            }
            detail_lines.push(Line::from(stack_spans));
            detail_lines.push(Line::from(""));
        }

        if let Some(highlights) = &selected.architectural_highlights {
            detail_lines.push(Line::from(vec![
                Span::styled("ARCHITECTURAL HIGHLIGHTS:", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
            ]));
            for h in highlights {
                detail_lines.push(Line::from(format!("• {}", h)));
            }
            detail_lines.push(Line::from(""));
        }

        detail_lines.push(Line::from(vec![
            Span::styled("LINKS (Clickable in modern terminals):", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
        ]));

        if let Some(gh) = &selected.github_url {
            detail_lines.push(Line::from(vec![
                Span::styled("• GitHub: ", Style::default().fg(app.theme.text_muted)),
                Span::styled(gh.as_str(), Style::default().fg(app.theme.accent_primary)),
            ]));
        }

        if let Some(live) = &selected.live_url {
            detail_lines.push(Line::from(vec![
                Span::styled("• Live:   ", Style::default().fg(app.theme.text_muted)),
                Span::styled(live.as_str(), Style::default().fg(app.theme.accent_secondary)),
            ]));
        }

        let detail_widget = Paragraph::new(detail_lines)
            .block(
                Block::default()
                    .title(" [Technical Dossier & ADRs] ")
                    .title_style(app.theme.title_style())
                    .borders(Borders::ALL)
                    .border_style(app.theme.border_style(false)),
            )
            .wrap(Wrap { trim: true });
        f.render_widget(detail_widget, chunks[1]);
    }
}
