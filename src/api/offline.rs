//! Embedded fallback datasets for 100% offline reliability.

use serde::{Deserialize, Serialize};

pub const EMBEDDED_PROJECTS_JSON: &str = include_str!("../../assets/projects.json");
#[allow(dead_code)]
pub const EMBEDDED_SKILLS_JSON: &str = include_str!("../../assets/skills.json");
pub const EMBEDDED_PROFILE_JSON: &str = include_str!("../../assets/profile.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetric {
    pub label: String,
    pub value: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectItem {
    pub id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub category: Option<String>,
    #[serde(default, alias = "tags", alias = "techStack")]
    pub tech_stack: Option<Vec<String>>,
    #[serde(default, alias = "githubUrl")]
    pub github_url: Option<String>,
    #[serde(default, alias = "liveUrl")]
    pub live_url: Option<String>,
    #[serde(default)]
    pub metrics: Option<Vec<ProjectMetric>>,
    #[serde(default, alias = "architectureHighlights")]
    pub architectural_highlights: Option<Vec<String>>,
    #[serde(default, alias = "systemRole")]
    pub system_role: Option<String>,
    #[serde(default, alias = "telemetryBadge")]
    pub telemetry_badge: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct SkillItem {
    pub name: String,
    pub category: Option<String>,
    pub proficiency: Option<u8>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileData {
    pub name: Option<String>,
    #[serde(default, alias = "title")]
    pub headline: Option<String>,
    pub bio: Option<String>,
    pub location: Option<String>,
    pub email: Option<String>,
    pub github: Option<String>,
    pub linkedin: Option<String>,
    pub website: Option<String>,
    #[serde(default)]
    pub about: Option<serde_json::Value>,
}

pub fn get_offline_projects() -> Vec<ProjectItem> {
    serde_json::from_str(EMBEDDED_PROJECTS_JSON).unwrap_or_default()
}

pub fn get_offline_profile() -> ProfileData {
    if let Ok(mut profile) = serde_json::from_str::<ProfileData>(EMBEDDED_PROFILE_JSON) {
        if profile.bio.is_none() {
            if let Some(ref about) = profile.about {
                if let Some(noir_bio) = about
                    .get("developer")
                    .and_then(|d| d.get("noir"))
                    .and_then(|n| n.as_str())
                {
                    profile.bio = Some(noir_bio.to_string());
                }
            }
        }
        if profile.headline.is_none() {
            profile.headline = Some("Systems Architect & Forward Deployed AI Engineer".to_string());
        }
        if profile.location.is_none() {
            profile.location = Some("Global / Remote".to_string());
        }
        if profile.website.is_none() {
            profile.website = Some("https://prateeq.in".to_string());
        }
        if profile.linkedin.is_none() {
            profile.linkedin = Some("https://linkedin.com/in/freshlimevodka".to_string());
        }
        return profile;
    }

    ProfileData {
        name: Some("Prateek Sharma".to_string()),
        headline: Some("Systems Architect & Forward Deployed AI Engineer".to_string()),
        bio: Some("Building resilient systems with minimal complexity. Deletion > Addition.".to_string()),
        location: Some("San Francisco / Global".to_string()),
        email: Some("prateeqsharma@gmail.com".to_string()),
        github: Some("https://github.com/prat3010".to_string()),
        linkedin: Some("https://linkedin.com/in/freshlimevodka".to_string()),
        website: Some("https://prateeq.in".to_string()),
        about: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedded_projects_deserialization() {
        let projects = get_offline_projects();
        assert!(!projects.is_empty(), "Embedded projects must not be empty");
        let first = &projects[0];
        assert!(!first.title.is_empty());
        assert!(first.tech_stack.is_some(), "tech_stack must deserialize from tags");
        assert!(first.github_url.is_some(), "github_url must deserialize from githubUrl");
        assert!(first.live_url.is_some(), "live_url must deserialize from liveUrl");
        assert!(first.architectural_highlights.is_some(), "architectural_highlights must deserialize from architectureHighlights");
    }

    #[test]
    fn test_embedded_profile_deserialization() {
        let profile = get_offline_profile();
        assert!(profile.name.is_some());
        assert!(profile.headline.is_some());
        assert!(profile.email.is_some());
        assert!(profile.github.is_some());
        assert!(profile.website.is_some());
        assert!(profile.bio.is_some(), "Bio must be extracted from about.developer.noir");
    }
}
