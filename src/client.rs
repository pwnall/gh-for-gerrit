use anyhow::{Context, Result};
use reqwest::{Client, StatusCode};
use std::path::PathBuf;

const GERRIT_MAGIC_PREFIX: &str = ")]}'\n";

pub struct GerritClient {
    client: Client,
    host: String,
    auth: Option<(String, String)>,
}

impl GerritClient {
    pub fn new(host: String) -> Self {
        let host_cleaned = host.trim_end_matches('/').to_string();

        let auth = std::env::var("GERRIT_USERNAME")
            .ok()
            .zip(std::env::var("GERRIT_PASSWORD").ok())
            .or_else(|| load_gitcookies(&host_cleaned));

        Self {
            client: Client::new(),
            host: host_cleaned,
            auth,
        }
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn request_builder(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let api_path = if self.auth.is_some() && !path.starts_with("/a/") {
            format!("/a{}", path)
        } else {
            path.to_string()
        };

        let url = format!("{}{}", self.host, api_path);
        let mut builder = self.client.request(method, &url);

        if let Some((user, pass)) = &self.auth {
            builder = builder.basic_auth(user, Some(pass));
        }

        builder
    }

    async fn request<T: for<'de> serde::Deserialize<'de>>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<T> {
        // Automatically prefix with /a/ if authenticated
        let api_path = if self.auth.is_some() && !path.starts_with("/a/") {
            format!("/a{}", path)
        } else {
            path.to_string()
        };

        let url = format!("{}{}", self.host, api_path);
        let mut builder = self.client.request(method, &url);

        if let Some((user, pass)) = &self.auth {
            builder = builder.basic_auth(user, Some(pass));
        }

        if let Some(b) = body {
            builder = builder.json(&b);
        }

        let response = builder.send().await?;
        let status = response.status();
        let res = response.text().await?;

        if status == StatusCode::UNAUTHORIZED {
            anyhow::bail!(
                "Authentication required (401). Check GERRIT_USERNAME, GERRIT_PASSWORD or ~/.gitcookies."
            );
        }
        if status == StatusCode::FORBIDDEN {
            anyhow::bail!("Access forbidden (403). Ensure the user has correct permissions.");
        }
        if !status.is_success() {
            anyhow::bail!("Gerrit API error: {} - {}", status, res);
        }

        let json_str = res.strip_prefix(GERRIT_MAGIC_PREFIX).unwrap_or(&res);

        if json_str.is_empty() {
            return Ok(serde_json::from_str("null")?);
        }

        serde_json::from_str(json_str)
            .with_context(|| format!("Failed to parse Gerrit JSON from: {}", json_str))
    }

    pub async fn fetch_json<T: for<'de> serde::Deserialize<'de>>(&self, path: &str) -> Result<T> {
        self.request(reqwest::Method::GET, path, None).await
    }

    pub async fn fetch_raw(&self, path: &str) -> Result<String> {
        let api_path = if self.auth.is_some() && !path.starts_with("/a/") {
            format!("/a{}", path)
        } else {
            path.to_string()
        };

        let url = format!("{}{}", self.host, api_path);
        let mut builder = self.client.request(reqwest::Method::GET, &url);

        if let Some((user, pass)) = &self.auth {
            builder = builder.basic_auth(user, Some(pass));
        }

        let response = builder.send().await?;
        let status = response.status();
        let res = response.text().await?;

        if status == StatusCode::UNAUTHORIZED {
            anyhow::bail!(
                "Authentication required (401). Check GERRIT_USERNAME, GERRIT_PASSWORD or ~/.gitcookies."
            );
        }
        if status == StatusCode::FORBIDDEN {
            anyhow::bail!("Access forbidden (403). Ensure the user has correct permissions.");
        }
        if !status.is_success() {
            anyhow::bail!("Gerrit API error: {} - {}", status, res);
        }

        Ok(res)
    }

    pub async fn put_json<T: for<'de> serde::Deserialize<'de>>(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<T> {
        self.request(reqwest::Method::PUT, path, Some(body)).await
    }

    pub async fn post_json<T: for<'de> serde::Deserialize<'de>>(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<T> {
        self.request(reqwest::Method::POST, path, Some(body)).await
    }

    pub async fn delete_json<T: for<'de> serde::Deserialize<'de>>(&self, path: &str) -> Result<T> {
        self.request(reqwest::Method::DELETE, path, None).await
    }
}

fn load_gitcookies(host_url: &str) -> Option<(String, String)> {
    let cookie_file = std::env::var("GIT_COOKIES_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home).join(".gitcookies")
        });

    let content = std::fs::read_to_string(cookie_file).ok()?;

    let target_domain = host_url
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or(host_url);

    for line in content.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() >= 7 {
            let domain = parts[0];
            let match_domain = if domain.starts_with('.') {
                target_domain.ends_with(domain) || target_domain == &domain[1..]
            } else {
                target_domain == domain
            };

            if match_domain {
                // value is typically username=password
                let val = parts[6];
                if let Some((user, pass)) = val.split_once('=') {
                    return Some((user.to_string(), pass.to_string()));
                }
            }
        }
    }

    None
}
