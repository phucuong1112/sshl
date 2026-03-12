//! GitHub Gist API integration for config sync.

use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::utils::error::{Result, SshlError};

const GITHUB_API_BASE: &str = "https://api.github.com";

/// GitHub Gist file content.
#[derive(Debug, Serialize, Deserialize)]
pub struct GistFile {
    pub filename: Option<String>,
    pub content: String,
}

/// GitHub Gist response.
#[derive(Debug, Deserialize)]
pub struct GistResponse {
    pub id: String,
    pub html_url: String,
    pub files: HashMap<String, GistFileResponse>,
    pub description: Option<String>,
    pub updated_at: String,
}

/// Individual file in a Gist response.
#[derive(Debug, Deserialize)]
pub struct GistFileResponse {
    pub filename: String,
    pub content: String,
    pub size: u64,
}

/// Create a new secret Gist.
pub async fn create_gist(
    token: &str,
    filename: &str,
    content: &str,
    description: &str,
) -> Result<GistResponse> {
    let client = reqwest::Client::new();
    let headers = build_headers(token)?;

    let mut files = HashMap::new();
    files.insert(
        filename.to_string(),
        serde_json::json!({ "content": content }),
    );

    let body = serde_json::json!({
        "description": description,
        "public": false,
        "files": files,
    });

    let resp = client
        .post(format!("{}/gists", GITHUB_API_BASE))
        .headers(headers)
        .json(&body)
        .send()
        .await
        .map_err(|e| SshlError::GistApi(format!("Failed to create gist: {}", e)))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(SshlError::GistApi(format!(
            "GitHub API error ({}): {}",
            status, text
        )));
    }

    resp.json::<GistResponse>()
        .await
        .map_err(|e| SshlError::GistApi(format!("Failed to parse response: {}", e)))
}

/// Update an existing Gist.
pub async fn update_gist(
    token: &str,
    gist_id: &str,
    filename: &str,
    content: &str,
    description: &str,
) -> Result<GistResponse> {
    let client = reqwest::Client::new();
    let headers = build_headers(token)?;

    let mut files = HashMap::new();
    files.insert(
        filename.to_string(),
        serde_json::json!({ "content": content }),
    );

    let body = serde_json::json!({
        "description": description,
        "files": files,
    });

    let resp = client
        .patch(format!("{}/gists/{}", GITHUB_API_BASE, gist_id))
        .headers(headers)
        .json(&body)
        .send()
        .await
        .map_err(|e| SshlError::GistApi(format!("Failed to update gist: {}", e)))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(SshlError::GistApi(format!(
            "GitHub API error ({}): {}",
            status, text
        )));
    }

    resp.json::<GistResponse>()
        .await
        .map_err(|e| SshlError::GistApi(format!("Failed to parse response: {}", e)))
}

/// Fetch a Gist by ID.
pub async fn fetch_gist(token: &str, gist_id: &str) -> Result<GistResponse> {
    let client = reqwest::Client::new();
    let headers = build_headers(token)?;

    let resp = client
        .get(format!("{}/gists/{}", GITHUB_API_BASE, gist_id))
        .headers(headers)
        .send()
        .await
        .map_err(|e| SshlError::GistApi(format!("Failed to fetch gist: {}", e)))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(SshlError::GistApi(format!(
            "GitHub API error ({}): {}",
            status, text
        )));
    }

    resp.json::<GistResponse>()
        .await
        .map_err(|e| SshlError::GistApi(format!("Failed to parse response: {}", e)))
}

/// Build the required headers for GitHub API.
fn build_headers(token: &str) -> Result<HeaderMap> {
    let mut headers = HeaderMap::new();
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(&format!("Bearer {}", token))
            .map_err(|e| SshlError::AuthFailed(format!("Invalid token: {}", e)))?,
    );
    headers.insert(
        ACCEPT,
        HeaderValue::from_static("application/vnd.github+json"),
    );
    headers.insert(USER_AGENT, HeaderValue::from_static("sshl"));
    Ok(headers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_headers() {
        let headers = build_headers("test_token").unwrap();
        assert!(headers.contains_key(AUTHORIZATION));
        assert!(headers.contains_key(ACCEPT));
        assert!(headers.contains_key(USER_AGENT));
    }

    #[test]
    fn test_gist_file_serialize() {
        let file = GistFile {
            filename: Some("ssh_config".to_string()),
            content: "Host test\n  HostName 10.0.0.1".to_string(),
        };
        let json = serde_json::to_string(&file).unwrap();
        assert!(json.contains("ssh_config"));
    }
}
