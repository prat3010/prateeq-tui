//! Application configuration, endpoint URLs, and runtime limits.
#![allow(dead_code)]

pub const APP_NAME: &str = "prateeq-tui";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AUTHOR: &str = "Prateek Sharma";

// Ecosystem Endpoints
pub const BASE_WEB_URL: &str = "https://prateeq.in";
pub const BASE_RAG_URL: &str = "https://rag.prateeq.in";

pub const API_PROJECTS_URL: &str = "https://prateeq.in/api/projects";
pub const API_SKILLS_URL: &str = "https://prateeq.in/api/skills";
pub const API_PROFILE_URL: &str = "https://prateeq.in/api/profile";
pub const API_AI_CHAT_URL: &str = "https://prateeq.in/api/terminal/ai-chat";
pub const API_QUERY_URL: &str = "https://prateeq.in/api/terminal/query";
pub const API_SNAKE_LEADERBOARD_URL: &str = "https://prateeq.in/api/terminal/snake-leaderboard";

// Operational Limits
pub const MAX_CONCURRENT_SSH_SESSIONS: usize = 50;
pub const SESSION_IDLE_TIMEOUT_SECS: u64 = 300; // 5 minutes
pub const HTTP_TIMEOUT_SECS: u64 = 8;
pub const AI_CHAT_TIMEOUT_SECS: u64 = 45;
pub const SNAKE_TICK_RATE_MS: u64 = 100;
pub const RENDER_FPS: u64 = 60;

#[derive(Debug, Clone)]
pub struct Config {
    pub serve_mode: bool,
    pub host: String,
    pub port: u16,
    pub offline_fallback: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            serve_mode: false,
            host: "0.0.0.0".to_string(),
            port: 2222,
            offline_fallback: true,
        }
    }
}
