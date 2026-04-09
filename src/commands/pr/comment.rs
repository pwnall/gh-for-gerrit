use crate::client::GerritClient;
use anyhow::{Context, Result, bail};
use serde_json::json;
use std::io::Read;

pub fn build_payload(body: Option<String>, body_file: Option<String>) -> Result<serde_json::Value> {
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

    if let Some(msg) = message {
        if msg.trim().is_empty() {
            bail!("Comment body cannot be empty");
        }
        Ok(json!({ "message": msg }))
    } else {
        bail!("Comment body must be provided via --body or --body-file");
    }
}

pub async fn execute(
    client: &GerritClient,
    change: &str,
    body: Option<String>,
    body_file: Option<String>,
    _create_if_none: bool,
    _delete_last: bool,
    _edit_last: bool,
    _editor: bool,
    _web: bool,
    _yes: bool,
) -> Result<()> {
    if _web || _editor || _edit_last || _delete_last {
        bail!("--web, --editor, --edit-last, and --delete-last are not yet implemented for Gerrit");
    }

    let payload = build_payload(body, body_file)?;
    let path = format!("/changes/{}/revisions/current/review", change);
    let _response: serde_json::Value = client.post_json(&path, payload).await?;

    println!("✓ Added comment to change {}", change);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_payload_body() {
        let payload = build_payload(Some("test comment".to_string()), None).unwrap();
        assert_eq!(payload["message"], "test comment");
    }

    #[test]
    fn test_build_payload_empty_body() {
        let result = build_payload(Some("".to_string()), None);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Comment body cannot be empty"
        );
    }

    #[test]
    fn test_build_payload_no_body() {
        let result = build_payload(None, None);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Comment body must be provided via --body or --body-file"
        );
    }
}
