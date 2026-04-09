use crate::client::GerritClient;
use anyhow::{Context, Result};
use reqwest::header::{HeaderName, HeaderValue};
use serde_json::{Value, json};
use std::str::FromStr;

fn generate_api_path(endpoint: &str) -> String {
    if endpoint.starts_with('/') {
        endpoint.to_string()
    } else {
        format!("/{}", endpoint)
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn execute(
    client: &GerritClient,
    endpoint: &str,
    fields: &[String],
    headers: &[String],
    hostname: &Option<String>,
    include: bool,
    input: &Option<String>,
    method: Option<&str>,
    raw_fields: &[String],
    _cache: &Option<String>,
    _jq: &Option<String>,
    _paginate: bool,
    _preview: &[String],
    silent: bool,
    _slurp: bool,
    _template: &Option<String>,
    _verbose: bool,
) -> Result<()> {
    let client_to_use = if let Some(h) = hostname {
        GerritClient::new(h.clone())
    } else {
        GerritClient::new(client.host().to_string())
    };

    let has_payload = !fields.is_empty() || !raw_fields.is_empty() || input.is_some();
    let actual_method_str = method.unwrap_or(if has_payload { "POST" } else { "GET" });
    let req_method = reqwest::Method::from_str(&actual_method_str.to_uppercase())?;
    let api_path = if endpoint.starts_with('/') {
        endpoint.to_string()
    } else {
        format!("/{}", endpoint)
    };

    let mut builder = client_to_use.request_builder(req_method.clone(), &api_path);

    // Headers
    for h in headers {
        if let Some((k, v)) = h.split_once(':') {
            let h_name = HeaderName::from_str(k.trim())?;
            let h_val = HeaderValue::from_str(v.trim())?;
            builder = builder.header(h_name, h_val);
        } else {
            anyhow::bail!("Header must be in key:value format");
        }
    }

    // Payload or query
    if let Some(file) = input {
        // Query params from fields
        let mut query = Vec::new();
        for f in raw_fields {
            let (k, v) = f
                .split_once('=')
                .context("Raw field must be in key=value format")?;
            query.push((k.to_string(), v.to_string()));
        }
        for f in fields {
            let (k, v) = f
                .split_once('=')
                .context("Field must be in key=value format")?;
            query.push((k.to_string(), v.to_string()));
        }
        if !query.is_empty() {
            builder = builder.query(&query);
        }

        if file == "-" {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut std::io::stdin(), &mut buf)?;
            builder = builder.body(buf);
        } else {
            let buf = std::fs::read(file)?;
            builder = builder.body(buf);
        }
    } else if !fields.is_empty() || !raw_fields.is_empty() {
        if req_method == reqwest::Method::GET {
            let mut query = Vec::new();
            for f in raw_fields {
                let (k, v) = f
                    .split_once('=')
                    .context("Raw field must be in key=value format")?;
                query.push((k.to_string(), v.to_string()));
            }
            for f in fields {
                let (k, v) = f
                    .split_once('=')
                    .context("Field must be in key=value format")?;
                query.push((k.to_string(), v.to_string()));
            }
            builder = builder.query(&query);
        } else {
            let mut map = serde_json::Map::new();
            for f in fields {
                let (k, v) = f
                    .split_once('=')
                    .context("Field must be in key=value format")?;
                let val: Value = if v == "true" {
                    json!(true)
                } else if v == "false" {
                    json!(false)
                } else if v == "null" {
                    json!(null)
                } else if let Ok(n) = v.parse::<i64>() {
                    json!(n)
                } else if let Ok(n) = v.parse::<f64>() {
                    json!(n)
                } else {
                    json!(v)
                };
                map.insert(k.to_string(), val);
            }
            for f in raw_fields {
                let (k, v) = f
                    .split_once('=')
                    .context("Raw field must be in key=value format")?;
                map.insert(k.to_string(), json!(v));
            }
            builder = builder.json(&map);
        }
    }

    let response = builder.send().await?;
    let status = response.status();
    let version = response.version();
    let headers_out = response.headers().clone();

    let res_text = response.text().await?;

    if include {
        let version_str = match version {
            reqwest::Version::HTTP_09 => "HTTP/0.9",
            reqwest::Version::HTTP_10 => "HTTP/1.0",
            reqwest::Version::HTTP_11 => "HTTP/1.1",
            reqwest::Version::HTTP_2 => "HTTP/2.0",
            reqwest::Version::HTTP_3 => "HTTP/3.0",
            _ => "HTTP",
        };
        println!("{} {}", version_str, status);
        for (k, v) in headers_out.iter() {
            println!("{}: {}", k, v.to_str().unwrap_or(""));
        }
        println!();
    }

    if !silent {
        // Strip Gerrit magic prefix if present
        let output = res_text.strip_prefix(")]}'\n").unwrap_or(&res_text);
        if !output.is_empty() {
            println!("{}", output);
        }
    }

    if !status.is_success() {
        anyhow::bail!("HTTP {}", status);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::generate_api_path;

    #[test]
    fn test_generate_api_path() {
        assert_eq!(generate_api_path("projects/"), "/projects/");
        assert_eq!(generate_api_path("/changes/123"), "/changes/123");
        assert_eq!(generate_api_path("a/b/c"), "/a/b/c");
    }
}
