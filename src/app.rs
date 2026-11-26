//! Application state machine, tabs, and input dispatching.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use crate::api::{ChatMessage, LeaderboardEntry, ProfileData, ProjectItem};
use crate::game::{Direction, SnakeGame};
use crate::ui::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Overview,
    Projects,
    Architecture,
    AiTwin,
    Arcade,
    Help,
}

impl ActiveTab {
    pub fn next(&self) -> Self {
        match self {
            Self::Overview => Self::Projects,
            Self::Projects => Self::Architecture,
            Self::Architecture => Self::AiTwin,
            Self::AiTwin => Self::Arcade,
            Self::Arcade => Self::Help,
            Self::Help => Self::Overview,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            Self::Overview => Self::Help,
            Self::Projects => Self::Overview,
            Self::Architecture => Self::Projects,
            Self::AiTwin => Self::Architecture,
            Self::Arcade => Self::AiTwin,
            Self::Help => Self::Arcade,
        }
    }
}

pub struct App {
    pub active_tab: ActiveTab,
    pub theme: Theme,
    pub should_quit: bool,
    pub is_offline: bool,
    pub latency_ms: Option<u128>,
    pub is_ssh_session: bool,
    pub client_ip: Option<String>,

    // Portfolio Data
    pub profile: ProfileData,
    pub projects: Vec<ProjectItem>,
    pub selected_project_idx: usize,

    // AI Twin Chat
    pub chat_messages: Vec<ChatMessage>,
    pub chat_input: String,
    pub streaming_response: String,
    pub is_streaming_ai: bool,
    pub pending_ai_query: Option<String>,

    // Snake Arcade
    pub snake_game: SnakeGame,
    pub leaderboard: Vec<LeaderboardEntry>,
}

impl App {
    pub fn new(is_ssh_session: bool, client_ip: Option<String>) -> Self {
        let (projects, is_offline) = (crate::api::offline::get_offline_projects(), false);
        let profile = crate::api::offline::get_offline_profile();

        Self {
            active_tab: ActiveTab::Overview,
            theme: Theme::default(),
            should_quit: false,
            is_offline,
            latency_ms: Some(18),
            is_ssh_session,
            client_ip,
            profile,
            projects,
            selected_project_idx: 0,
            chat_messages: Vec::new(),
            chat_input: String::new(),
            streaming_response: String::new(),
            is_streaming_ai: false,
            pending_ai_query: None,
            snake_game: SnakeGame::new(20, 15),
            leaderboard: Vec::new(),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        // Global Quit
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return;
        }

        // Help Modal Toggle
        if key.code == KeyCode::Char('?') {
            self.active_tab = if self.active_tab == ActiveTab::Help {
                ActiveTab::Overview
            } else {
                ActiveTab::Help
            };
            return;
        }

        // Global Tab Navigation
        match key.code {
            KeyCode::Tab => {
                self.active_tab = self.active_tab.next();
                return;
            }
            KeyCode::BackTab => {
                self.active_tab = self.active_tab.prev();
                return;
            }
            KeyCode::Char('1') if self.active_tab != ActiveTab::AiTwin => {
                self.active_tab = ActiveTab::Overview;
                return;
            }
            KeyCode::Char('2') if self.active_tab != ActiveTab::AiTwin => {
                self.active_tab = ActiveTab::Projects;
                return;
            }
            KeyCode::Char('3') if self.active_tab != ActiveTab::AiTwin => {
                self.active_tab = ActiveTab::Architecture;
                return;
            }
            KeyCode::Char('4') if self.active_tab != ActiveTab::AiTwin => {
                self.active_tab = ActiveTab::AiTwin;
                return;
            }
            KeyCode::Char('5') if self.active_tab != ActiveTab::AiTwin => {
                self.active_tab = ActiveTab::Arcade;
                return;
            }
            KeyCode::Char('6') if self.active_tab != ActiveTab::AiTwin => {
                self.active_tab = ActiveTab::Help;
                return;
            }
            _ => {}
        }

        // View-Specific Keybindings
        match self.active_tab {
            ActiveTab::Overview | ActiveTab::Architecture | ActiveTab::Help => {
                if key.code == KeyCode::Char('q') {
                    self.should_quit = true;
                }
            }
            ActiveTab::Projects => match key.code {
                KeyCode::Char('q') => self.should_quit = true,
                KeyCode::Char('j') | KeyCode::Down => {
                    if !self.projects.is_empty() && self.selected_project_idx + 1 < self.projects.len() {
                        self.selected_project_idx += 1;
                    }
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    if self.selected_project_idx > 0 {
                        self.selected_project_idx -= 1;
                    }
                }
                _ => {}
            },
            ActiveTab::AiTwin => match key.code {
                KeyCode::Esc => {
                    self.active_tab = ActiveTab::Overview;
                }
                KeyCode::Enter => {
                    if !self.chat_input.trim().is_empty() && !self.is_streaming_ai {
                        let query = self.chat_input.trim().to_string();
                        self.chat_input.clear();
                        self.chat_messages.push(ChatMessage {
                            role: "user".to_string(),
                            content: query.clone(),
                        });
                        self.pending_ai_query = Some(query);
                        self.is_streaming_ai = true;
                        self.streaming_response.clear();
                    }
                }
                KeyCode::Backspace => {
                    self.chat_input.pop();
                }
                KeyCode::Char(c) => {
                    self.chat_input.push(c);
                }
                _ => {}
            },
            ActiveTab::Arcade => match key.code {
                KeyCode::Char('q') => self.should_quit = true,
                KeyCode::Char(' ') => {
                    self.snake_game.start();
                }
                KeyCode::Char('w') | KeyCode::Up => {
                    self.snake_game.change_direction(Direction::Up);
                }
                KeyCode::Char('s') | KeyCode::Down => {
                    self.snake_game.change_direction(Direction::Down);
                }
                KeyCode::Char('a') | KeyCode::Left => {
                    self.snake_game.change_direction(Direction::Left);
                }
                KeyCode::Char('d') | KeyCode::Right => {
                    self.snake_game.change_direction(Direction::Right);
                }
                KeyCode::Char('p') => {
                    self.snake_game.toggle_pause();
                }
                _ => {}
            },
        }
    }

    pub fn append_ai_delta(&mut self, delta: &str) {
        self.streaming_response.push_str(delta);
    }

    pub fn finish_ai_stream(&mut self) {
        if !self.streaming_response.is_empty() {
            self.chat_messages.push(ChatMessage {
                role: "assistant".to_string(),
                content: std::mem::take(&mut self.streaming_response),
            });
        }
        self.is_streaming_ai = false;
    }

    pub fn set_ai_error(&mut self, error: &str) {
        self.chat_messages.push(ChatMessage {
            role: "assistant".to_string(),
            content: format!("⚠️ {}", error),
        });
        self.streaming_response.clear();
        self.is_streaming_ai = false;
    }

    pub fn tick(&mut self) {
        if self.active_tab == ActiveTab::Arcade {
            self.snake_game.tick();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_active_tab_cycling() {
        let mut tab = ActiveTab::Overview;
        tab = tab.next();
        assert_eq!(tab, ActiveTab::Projects);
        tab = tab.next();
        assert_eq!(tab, ActiveTab::Architecture);
        tab = tab.next();
        assert_eq!(tab, ActiveTab::AiTwin);
        tab = tab.next();
        assert_eq!(tab, ActiveTab::Arcade);
        tab = tab.next();
        assert_eq!(tab, ActiveTab::Help);
        tab = tab.next();
        assert_eq!(tab, ActiveTab::Overview);

        tab = tab.prev();
        assert_eq!(tab, ActiveTab::Help);
    }

    #[test]
    fn test_app_key_navigation_and_quit() {
        let mut app = App::new(false, None);
        assert_eq!(app.active_tab, ActiveTab::Overview);

        // Tab switches to Projects
        app.handle_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(app.active_tab, ActiveTab::Projects);

        // '3' jumps to Architecture
        app.handle_key(KeyEvent::new(KeyCode::Char('3'), KeyModifiers::NONE));
        assert_eq!(app.active_tab, ActiveTab::Architecture);

        // '?' toggles Help
        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
        assert_eq!(app.active_tab, ActiveTab::Help);
        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
        assert_eq!(app.active_tab, ActiveTab::Overview);

        // 'q' quits from overview
        assert!(!app.should_quit);
        app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
        assert!(app.should_quit);

        // Ctrl+C quits from anywhere
        let mut app2 = App::new(false, None);
        assert!(!app2.should_quit);
        app2.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app2.should_quit);
    }
}
