use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::config::Config;

#[derive(Debug, Clone)]
pub struct YouTrackClient {
    base_url: String,
    token: String,
    client: reqwest::Client,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Issue {
    #[serde(rename = "idReadable")]
    pub id_readable: Option<String>,
    pub id: Option<String>,
    pub summary: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "project")]
    pub project: Option<ProjectRef>,
    #[serde(rename = "created")]
    pub created: Option<i64>,
    #[serde(rename = "updated")]
    pub updated: Option<i64>,
    #[serde(rename = "resolved")]
    pub resolved: Option<i64>,
    #[serde(flatten)]
    pub fields: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectRef {
    pub id: Option<String>,
    #[serde(rename = "name")]
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: Option<String>,
    pub name: Option<String>,
    pub short_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: Option<String>,
    pub login: Option<String>,
    #[serde(rename = "fullName")]
    pub full_name: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IssuesResponse {
    #[serde(default)]
    pub issues: Vec<Issue>,
}

impl YouTrackClient {
    pub fn new(config: &Config) -> Result<Self> {
        config.validate()?;

        let base_url = config.url.as_ref().unwrap().trim_end_matches('/').to_string();
        let token = config.token.as_ref().unwrap().clone();

        let client = reqwest::Client::builder()
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            base_url,
            token,
            client,
        })
    }

    fn request(&self, method: reqwest::Method, endpoint: &str) -> reqwest::RequestBuilder {
        let url = format!("{}/api{}", self.base_url, endpoint);
        self.client
            .request(method, &url)
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
    }

    pub async fn get_current_user(&self) -> Result<User> {
        let response = self
            .request(reqwest::Method::GET, "/users/me")
            .send()
            .await
            .context("Failed to send request")?
            .error_for_status()
            .context("API request failed")?
            .json::<User>()
            .await
            .context("Failed to parse response")?;

        Ok(response)
    }

    pub async fn get_issue(&self, issue_id: &str) -> Result<Issue> {
        let endpoint = format!("/issues/{}", issue_id);
        let response = self
            .request(reqwest::Method::GET, &endpoint)
            .send()
            .await
            .context("Failed to send request")?
            .error_for_status()
            .context("API request failed")?
            .json::<Issue>()
            .await
            .context("Failed to parse response")?;

        Ok(response)
    }

    pub async fn create_issue(&self, project_id: &str, summary: &str, description: Option<&str>) -> Result<Issue> {
        let mut body = serde_json::json!({
            "project": {
                "id": project_id
            },
            "summary": summary
        });

        if let Some(desc) = description {
            body["description"] = serde_json::Value::String(desc.to_string());
        }

        let response = self
            .request(reqwest::Method::POST, "/issues")
            .json(&body)
            .send()
            .await
            .context("Failed to send request")?
            .error_for_status()
            .context("API request failed")?
            .json::<Issue>()
            .await
            .context("Failed to parse response")?;

        Ok(response)
    }

    pub async fn search_issues(&self, query: &str, limit: Option<usize>) -> Result<Vec<Issue>> {
        let mut url = format!("/issues?query={}", urlencoding::encode(query));
        if let Some(limit) = limit {
            url.push_str(&format!("&$top={}", limit));
        }
        
        // Add fields parameter to get necessary data
        url.push_str("&fields=idReadable,id,summary,description,project(name,id),created,updated,resolved");

        let response_text = self
            .request(reqwest::Method::GET, &url)
            .send()
            .await
            .context("Failed to send request")?
            .error_for_status()
            .context("API request failed")?
            .text()
            .await
            .context("Failed to read response")?;
        
        // Try parsing as array first (modern YouTrack API format)
        let issues = if let Ok(issues) = serde_json::from_str::<Vec<Issue>>(&response_text) {
            issues
        } else if let Ok(response_obj) = serde_json::from_str::<IssuesResponse>(&response_text) {
            response_obj.issues
        } else {
            // If both fail, try to parse as a single object that might be an issue
            anyhow::bail!("Failed to parse response as array or object. Response: {}", response_text.chars().take(200).collect::<String>());
        };

        Ok(issues)
    }

    pub async fn get_projects(&self) -> Result<Vec<Project>> {
        let response = self
            .request(reqwest::Method::GET, "/admin/projects")
            .send()
            .await
            .context("Failed to send request")?
            .error_for_status()
            .context("API request failed")?
            .json::<Vec<Project>>()
            .await
            .context("Failed to parse response")?;

        Ok(response)
    }

    pub async fn get_project(&self, project_id: &str) -> Result<Project> {
        let endpoint = format!("/admin/projects/{}", project_id);
        let response = self
            .request(reqwest::Method::GET, &endpoint)
            .send()
            .await
            .context("Failed to send request")?
            .error_for_status()
            .context("API request failed")?
            .json::<Project>()
            .await
            .context("Failed to parse response")?;

        Ok(response)
    }

    pub async fn update_issue(&self, issue_id: &str, summary: Option<&str>, description: Option<&str>) -> Result<Issue> {
        let mut body = serde_json::Map::new();
        
        if let Some(s) = summary {
            body.insert("summary".to_string(), serde_json::Value::String(s.to_string()));
        }
        
        if let Some(d) = description {
            body.insert("description".to_string(), serde_json::Value::String(d.to_string()));
        }

        let endpoint = format!("/issues/{}", issue_id);
        let response = self
            .request(reqwest::Method::POST, &endpoint)
            .json(&body)
            .send()
            .await
            .context("Failed to send request")?
            .error_for_status()
            .context("API request failed")?
            .json::<Issue>()
            .await
            .context("Failed to parse response")?;

        Ok(response)
    }
}

