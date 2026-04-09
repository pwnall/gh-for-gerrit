use crate::client::GerritClient;
use anyhow::{Context, Result};
use serde_json::json;
use std::io::Read;

pub fn build_payload(
    approve: bool,
    body: Option<String>,
    body_file: Option<String>,
    _comment: bool,
    request_changes: bool,
) -> Result<serde_json::Value> {
    let mut message = body;

    if let Some(file_path) = body_file {
        if file_path == "-" {
            let mut buffer = String::new();
            std::io::stdin()
                .read_to_string(&mut buffer)
                .context("Failed to read from stdin")?;
            message = Some(buffer);
        } else {
            let content = std::fs::read_to_string(&file_path)
                .with_context(|| format!("Failed to read body-file: {}", file_path))?;
            message = Some(content);
        }
    }

    let mut payload = serde_json::Map::new();

    if let Some(msg) = message {
        if !msg.is_empty() {
            payload.insert("message".to_string(), json!(msg));
        }
    }

    let mut labels = serde_json::Map::new();
    if approve {
        labels.insert("Code-Review".to_string(), json!(2));
    } else if request_changes {
        labels.insert("Code-Review".to_string(), json!(-1));
    }

    if !labels.is_empty() {
        payload.insert("labels".to_string(), json!(labels));
    }

    Ok(json!(payload))
}

pub async fn execute(
    client: &GerritClient,
    change: &str,
    approve: bool,
    body: Option<String>,
    body_file: Option<String>,
    comment: bool,
    request_changes: bool,
) -> Result<()> {
    let payload = build_payload(approve, body, body_file, comment, request_changes)?;
    let path = format!("/changes/{}/revisions/current/review", change);
    let _response: serde_json::Value = client.post_json(&path, payload).await?;

    println!("Submitted review for change {}", change);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_payload_approve() {
        let payload = build_payload(true, None, None, false, false).unwrap();
        assert_eq!(payload["labels"]["Code-Review"], 2);
        assert!(payload.get("message").is_none());
    }

    #[test]
    fn test_build_payload_request_changes_with_body() {
        let payload =
            build_payload(false, Some("Needs work".to_string()), None, false, true).unwrap();
        assert_eq!(payload["labels"]["Code-Review"], -1);
        assert_eq!(payload["message"], "Needs work");
    }

    #[test]
    fn test_build_payload_comment() {
        let payload =
            build_payload(false, Some("Just a comment".to_string()), None, true, false).unwrap();
        assert!(payload.get("labels").is_none());
        assert_eq!(payload["message"], "Just a comment");
    }
}
