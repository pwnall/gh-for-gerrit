use crate::client::GerritClient;
use crate::models::ChangeInfo;
use anyhow::{Context, Result};
use serde_json::json;

pub fn build_endpoint(change: &str) -> String {
    format!("/changes/{}/revert", change)
}

pub fn compute_revert_message(
    original_subject: Option<&str>,
    new_title: Option<&str>,
    new_body: Option<&str>,
) -> String {
    let final_title = match new_title {
        Some(t) => t.to_string(),
        None => match original_subject {
            Some(subj) => format!("Revert \"{}\"", subj),
            None => "Revert".to_string(),
        },
    };

    let final_body = new_body.unwrap_or_default();

    if final_body.is_empty() {
        final_title
    } else {
        format!("{}\n\n{}", final_title, final_body)
    }
}

pub async fn execute(
    client: &GerritClient,
    change_id: &str,
    body: Option<String>,
    body_file: Option<String>,
    draft: bool,
    title: Option<String>,
) -> Result<()> {
    let endpoint = build_endpoint(change_id);

    let mut new_body = body.clone();
    if let Some(file_path) = body_file {
        if file_path == "-" {
            let mut input = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)
                .context("Failed to read from stdin")?;
            new_body = Some(input);
        } else {
            let content = std::fs::read_to_string(&file_path)
                .with_context(|| format!("Failed to read body file '{}'", file_path))?;
            new_body = Some(content);
        }
    }

    let mut payload = serde_json::Map::new();

    if title.is_some() || new_body.is_some() {
        let original_subject = if title.is_none() {
            let change_info: ChangeInfo = client
                .fetch_json(&format!("/changes/{}", change_id))
                .await
                .context("Failed to fetch change details for default revert title")?;
            Some(change_info.subject)
        } else {
            None
        };

        let message = compute_revert_message(
            original_subject.as_deref(),
            title.as_deref(),
            new_body.as_deref(),
        );

        payload.insert("message".to_string(), json!(message));
    }

    if draft {
        payload.insert("work_in_progress".to_string(), json!(true));
    }

    let response: serde_json::Value = client
        .post_json(&endpoint, json!(payload))
        .await
        .context("Failed to revert change")?;

    let change: ChangeInfo =
        serde_json::from_value(response).context("Failed to parse revert response")?;

    println!("✓ Reverted change {} ({})", change._number, change.subject);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_endpoint() {
        assert_eq!(build_endpoint("123"), "/changes/123/revert");
    }

    #[test]
    fn test_compute_revert_message_title_and_body() {
        let res = compute_revert_message(None, Some("My Title"), Some("My Body"));
        assert_eq!(res, "My Title\n\nMy Body");
    }

    #[test]
    fn test_compute_revert_message_only_title() {
        let res = compute_revert_message(None, Some("My Title"), None);
        assert_eq!(res, "My Title");
    }

    #[test]
    fn test_compute_revert_message_only_body_with_subject() {
        let res = compute_revert_message(Some("Original Subject"), None, Some("My Body"));
        assert_eq!(res, "Revert \"Original Subject\"\n\nMy Body");
    }

    #[test]
    fn test_compute_revert_message_only_body_no_subject() {
        let res = compute_revert_message(None, None, Some("My Body"));
        assert_eq!(res, "Revert\n\nMy Body");
    }
}
