//! AI Twin Conversational View with SSE streaming tokens.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use crate::app::App;

pub fn render_chat(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(10),   // Message History
            Constraint::Length(3), // Input Prompt Box
        ])
        .split(area);

    let mut message_lines = Vec::new();

    if app.chat_messages.is_empty() && app.streaming_response.is_empty() {
        message_lines.push(Line::from(vec![
            Span::styled("PRATEEQ'S AI TWIN & COGNITIVE TWIN", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
        ]));
        message_lines.push(Line::from(""));
        message_lines.push(Line::from("Ask me anything about Prateek's software architecture, production systems, or philosophies."));
        message_lines.push(Line::from("Connected live via SSE to Retriever on Oracle Cloud VPS."));
        message_lines.push(Line::from(""));
        message_lines.push(Line::from(vec![
            Span::styled("SUGGESTED PROMPTS TO TRY:", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
        ]));
        message_lines.push(Line::from("• 'Explain your architectural rules for Retriever.'"));
        message_lines.push(Line::from("• 'What is the Ponytail Principle in your codebase?'"));
        message_lines.push(Line::from("• 'How does your client escrow and scoping engine work?'"));
        message_lines.push(Line::from("• 'What were the toughest production war stories you faced?'"));
    } else {
        for msg in &app.chat_messages {
            let is_user = msg.role == "user";
            let prefix = if is_user { "▶ YOU: " } else { "🤖 AI TWIN: " };
            let prefix_style = if is_user {
                Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)
            };

            message_lines.push(Line::from(vec![
                Span::styled(prefix, prefix_style),
                Span::styled(&msg.content, Style::default().fg(app.theme.text)),
            ]));
            message_lines.push(Line::from(""));
        }

        // Render current streaming tokens
        if !app.streaming_response.is_empty() {
            message_lines.push(Line::from(vec![
                Span::styled("🤖 AI TWIN: ", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
                Span::styled(&app.streaming_response, Style::default().fg(app.theme.text)),
                Span::styled(" █", Style::default().fg(app.theme.accent_primary)), // Blinking block cursor
            ]));
        } else if app.is_streaming_ai {
            message_lines.push(Line::from(vec![
                Span::styled("⚡ [Neural Thinking... Querying pgvector & Oracle Cloud VPS]", Style::default().fg(app.theme.accent_warning).add_modifier(Modifier::ITALIC)),
            ]));
        }
    }

    let history_widget = Paragraph::new(message_lines)
        .block(
            Block::default()
                .title(" [04] Live AI Twin Stream (SSE: rag.prateeq.in) ")
                .title_style(app.theme.title_style())
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(true)),
        )
        .wrap(Wrap { trim: true });
    f.render_widget(history_widget, chunks[0]);

    // Bottom Input Box
    let input_line = Line::from(vec![
        Span::styled(" ❯ ", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
        Span::styled(&app.chat_input, Style::default().fg(app.theme.text)),
        Span::styled("▏", Style::default().fg(app.theme.accent_primary)), // Input cursor
    ]);

    let input_widget = Paragraph::new(input_line)
        .block(
            Block::default()
                .title(" Prompt (Press Enter to send) ")
                .title_style(Style::default().fg(app.theme.text_muted))
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(true)),
        );
    f.render_widget(input_widget, chunks[1]);
}
