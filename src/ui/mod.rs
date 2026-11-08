//! UI module orchestrating layout, themes, and screen widgets.

pub mod architecture;
pub mod chat;
pub mod footer;
pub mod header;
pub mod help;
pub mod overview;
pub mod projects;
pub mod snake;
pub mod theme;

use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};
use crate::app::{ActiveTab, App};

pub fn render(f: &mut Frame, app: &App) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // Header
            Constraint::Min(10),   // Active Content View
            Constraint::Length(2), // Footer
        ])
        .split(size);

    // 1. Header
    header::render_header(f, app, chunks[0]);

    // 2. Active Tab View
    match app.active_tab {
        ActiveTab::Overview => overview::render_overview(f, app, chunks[1]),
        ActiveTab::Projects => projects::render_projects(f, app, chunks[1]),
        ActiveTab::Architecture => architecture::render_architecture(f, app, chunks[1]),
        ActiveTab::AiTwin => chat::render_chat(f, app, chunks[1]),
        ActiveTab::Arcade => snake::render_snake(f, app, chunks[1]),
        ActiveTab::Help => help::render_help(f, app, chunks[1]),
    }

    // 3. Footer
    footer::render_footer(f, app, chunks[2]);
}
