//! Embedded fallback datasets for 100% offline reliability.

use serde::{Deserialize, Serialize};

pub const EMBEDDED_PROJECTS_JSON: &str = include_str!("../../assets/projects.json");
pub const EMBEDDED_SKILLS_JSON: &str = include_str!("../../assets/skills.json");
pub const EMBEDDED_PROFILE_JSON: &str = include_str!("../../assets/profile.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectItem {
    pub id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub tech_stack: Option<Vec<String>>,
    pub github_url: Option<String>,
    pub live_url: Option<String>,
    pub metrics: Option<String>,
    pub architectural_highlights: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillItem {
    pub name: String,
    pub category: Option<String>,
    pub proficiency: Option<u8>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileData {
    pub name: Option<String>,
    pub headline: Option<String>,
    pub bio: Option<String>,
    pub location: Option<String>,
    pub email: Option<String>,
    pub github: Option<String>,
    pub linkedin: Option<String>,
    pub website: Option<String>,
}

pub fn get_offline_projects() -> Vec<ProjectItem> {
    serde_json::from_str(EMBEDDED_PROJECTS_JSON).unwrap_or_else(|_| Vec::new())
}

pub fn get_offline_profile() -> ProfileData {
    serde_json::from_str(EMBEDDED_PROFILE_JSON).unwrap_or_else(|_| ProfileData {
        name: Some("Prateek Sharma".to_string()),
        headline: Some("Systems Architect & Forward Deployed AI Engineer".to_string()),
        bio: Some("Building resilient systems with minimal complexity. Deletion > Addition.".to_string()),
        location: Some("San Francisco / Global".to_string()),
        email: Some("prateeqsharma@gmail.com".to_string()),
        github: Some("https://github.com/prat3010".to_string()),
        linkedin: Some("https://linkedin.com/in/prat3010".to_string()),
        website: Some("https://prateeq.in".to_string()),
    })
}
