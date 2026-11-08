//! Asynchronous HTTP Client for fetching portfolio data and ecosystem status.

use std::time::Duration;
use reqwest::Client;
use crate::config::{API_PROFILE_URL, API_PROJECTS_URL, HTTP_TIMEOUT_SECS};
use crate::api::offline::{get_offline_profile, get_offline_projects, ProfileData, ProjectItem};

#[derive(Clone)]
pub struct ApiClient {
    client: Client,
}

impl ApiClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(HTTP_TIMEOUT_SECS))
            .user_agent("prateeq-tui/1.0.0")
            .build()
            .unwrap_or_else(|_| Client::new());

        Self { client }
    }

    pub async fn fetch_projects(&self) -> (Vec<ProjectItem>, bool) {
        match self.client.get(API_PROJECTS_URL).send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(projects) = resp.json::<Vec<ProjectItem>>().await {
                    return (projects, false);
                }
            }
            _ => {}
        }
        (get_offline_projects(), true)
    }

    pub async fn fetch_profile(&self) -> (ProfileData, bool) {
        match self.client.get(API_PROFILE_URL).send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(profile) = resp.json::<ProfileData>().await {
                    return (profile, false);
                }
            }
            _ => {}
        }
        (get_offline_profile(), true)
    }

    pub async fn check_latency(&self) -> Option<u128> {
        let start = std::time::Instant::now();
        let ping_url = format!("{}/api/projects", crate::config::BASE_WEB_URL);
        match self.client.head(&ping_url).send().await {
            Ok(_) => Some(start.elapsed().as_millis()),
            Err(_) => None,
        }
    }
}
