//! Client for Snake Arcade global leaderboard API.

use std::time::Duration;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::config::{API_SNAKE_LEADERBOARD_URL, HTTP_TIMEOUT_SECS};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub player_name: String,
    pub score: u32,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardResponse {
    pub success: bool,
    pub leaderboard: Vec<LeaderboardEntry>,
    #[serde(rename = "globalRecord")]
    pub global_record: Option<LeaderboardEntry>,
}

#[derive(Debug, Serialize)]
#[allow(dead_code)]
struct SubmitScorePayload<'a> {
    player_name: &'a str,
    score: u32,
}

pub struct LeaderboardClient {
    client: Client,
}

impl LeaderboardClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(HTTP_TIMEOUT_SECS))
            .build()
            .unwrap_or_else(|_| Client::new());

        Self { client }
    }

    pub async fn fetch_leaderboard(&self) -> Option<LeaderboardResponse> {
        let res = self.client.get(API_SNAKE_LEADERBOARD_URL).send().await.ok()?;
        res.json::<LeaderboardResponse>().await.ok()
    }

    #[allow(dead_code)]
    pub async fn submit_score(&self, name: &str, score: u32) -> Option<LeaderboardResponse> {
        let payload = SubmitScorePayload {
            player_name: name,
            score,
        };
        let res = self
            .client
            .post(API_SNAKE_LEADERBOARD_URL)
            .json(&payload)
            .send()
            .await
            .ok()?;
        res.json::<LeaderboardResponse>().await.ok()
    }
}
