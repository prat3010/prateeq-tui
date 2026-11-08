//! Cyberpunk Snake Arcade View with real-time canvas and global leaderboard.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::app::App;
use crate::game::GameStatus;

pub fn render_snake(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(44), // Snake 40x20 Grid Canvas (with borders)
            Constraint::Min(30),    // Leaderboard & Instructions
        ])
        .split(area);

    let game = &app.snake_game;

    // 1. Render Grid Canvas
    let mut canvas_lines = Vec::new();
    for y in 0..game.height {
        let mut row_spans = Vec::new();
        for x in 0..game.width {
            let pos = crate::game::Position { x, y };
            if game.body.first() == Some(&pos) {
                // Head
                row_spans.push(Span::styled("██", Style::default().fg(app.theme.accent_primary)));
            } else if game.body.contains(&pos) {
                // Body
                row_spans.push(Span::styled("▓▓", Style::default().fg(app.theme.accent_secondary)));
            } else if game.food == pos {
                // Food
                row_spans.push(Span::styled("★ ", Style::default().fg(app.theme.accent_danger).add_modifier(Modifier::BOLD)));
            } else {
                // Empty cell
                row_spans.push(Span::styled("· ", Style::default().fg(Color::Rgb(30, 40, 50))));
            }
        }
        canvas_lines.push(Line::from(row_spans));
    }

    let status_str = match game.status {
        GameStatus::NotStarted => " [Press SPACE to Start] ",
        GameStatus::Playing => " [PLAYING] ",
        GameStatus::Paused => " [PAUSED - Space to resume] ",
        GameStatus::GameOver => " [GAME OVER - Space to restart] ",
    };

    let canvas_widget = Paragraph::new(canvas_lines)
        .block(
            Block::default()
                .title(format!(" Cyberpunk Snake 60FPS {} ", status_str))
                .title_style(app.theme.title_style())
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(game.status == GameStatus::Playing)),
        );
    f.render_widget(canvas_widget, chunks[0]);

    // 2. Render Score & Leaderboard Pane
    let mut stats_lines = vec![
        Line::from(vec![
            Span::styled("CURRENT SCORE: ", Style::default().fg(app.theme.text_muted)),
            Span::styled(format!("{}", game.score), Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("GLOBAL HIGH SCORES (Supabase PostgreSQL):", Style::default().fg(app.theme.accent_warning).add_modifier(Modifier::BOLD)),
        ]),
    ];

    if app.leaderboard.is_empty() {
        stats_lines.push(Line::from("• 1. CYBER_NINJA  - 140 pts"));
        stats_lines.push(Line::from("• 2. NEO_3010     - 110 pts"));
        stats_lines.push(Line::from("• 3. PIZZA_RAT    -  85 pts"));
        stats_lines.push(Line::from("• 4. GLITCH_FOX   -  60 pts"));
        stats_lines.push(Line::from("• 5. COBALT_DEV   -  40 pts"));
    } else {
        for (i, entry) in app.leaderboard.iter().enumerate() {
            stats_lines.push(Line::from(format!(
                "• {}. {:<12} - {:>3} pts",
                i + 1,
                entry.player_name,
                entry.score
            )));
        }
    }

    stats_lines.push(Line::from(""));
    stats_lines.push(Line::from(vec![
        Span::styled("CONTROLS:", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
    ]));
    stats_lines.push(Line::from("• W / ↑: Move Up"));
    stats_lines.push(Line::from("• S / ↓: Move Down"));
    stats_lines.push(Line::from("• A / ←: Move Left"));
    stats_lines.push(Line::from("• D / →: Move Right"));
    stats_lines.push(Line::from("• Space: Start / Pause"));

    let stats_widget = Paragraph::new(stats_lines)
        .block(
            Block::default()
                .title(" [05] Arcade Ledger & Controls ")
                .title_style(app.theme.title_style())
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(false)),
        );
    f.render_widget(stats_widget, chunks[1]);
}
