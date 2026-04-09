use crate::client::GerritClient;
use crate::models::CommitInfo;
use anyhow::{Context, Result};
use serde_json::json;

pub fn compute_new_message(
    old_message: &str,
    new_title: Option<&str>,
    new_body: Option<&str>,
) -> String {
    let (old_title, old_body) = if let Some(idx) = old_message.find("\n\n") {
        (&old_message[..idx], &old_message[idx + 2..])
    } else if let Some(idx) = old_message.find('\n') {
        (&old_message[..idx], "")
    } else {
        (old_message, "")
    };

    let final_title = new_title.unwrap_or(old_title).trim();
    let final_body = new_body.unwrap_or(old_body).trim();

    if final_body.is_empty() {
        format!("{}\n", final_title)
    } else {
        format!("{}\n\n{}\n", final_title, final_body)
    }
}

pub async fn execute(
    client: &GerritClient,
    change: &str,
    add_assignee: &[String],
    add_label: &[String],
    add_reviewer: &[String],
    base: &Option<String>,
    body: &Option<String>,
    body_file: &Option<String>,
    remove_assignee: &[String],
    remove_label: &[String],
    remove_reviewer: &[String],
    title: &Option<String>,
) -> Result<()> {
    // 1. Move branch (base)
    if let Some(destination_branch) = base {
        let path = format!("/changes/{}/move", change);
        let payload = json!({
            "destination_branch": destination_branch
        });
        client
            .post_json::<serde_json::Value>(&path, payload)
            .await?;
    }

    // 2. Assignee
    if !remove_assignee.is_empty() {
        let path = format!("/changes/{}/assignee", change);
        client.delete_json::<serde_json::Value>(&path).await?;
    }

    if let Some(assignee) = add_assignee.last() {
        let path = format!("/changes/{}/assignee", change);
        let payload = json!({ "assignee": assignee });
        client.put_json::<serde_json::Value>(&path, payload).await?;
    }

    // 3. Reviewers
    for reviewer in remove_reviewer {
        let path = format!("/changes/{}/reviewers/{}/delete", change, reviewer);
        client
            .post_json::<serde_json::Value>(&path, json!({}))
            .await?;
    }

    for reviewer in add_reviewer {
        let path = format!("/changes/{}/reviewers", change);
        let payload = json!({ "reviewer": reviewer });
        client
            .post_json::<serde_json::Value>(&path, payload)
            .await?;
    }

    // 4. Labels (hashtags)
    if !add_label.is_empty() || !remove_label.is_empty() {
        let path = format!("/changes/{}/hashtags", change);
        let payload = json!({
            "add": add_label,
            "remove": remove_label
        });
        client
            .post_json::<serde_json::Value>(&path, payload)
            .await?;
    }

    // 5. Title and Body
    let mut new_body = body.clone();
    if let Some(file_path) = body_file {
        if file_path == "-" {
            let mut input = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)
                .context("Failed to read from stdin")?;
            new_body = Some(input);
        } else {
            let content = std::fs::read_to_string(file_path)
                .with_context(|| format!("Failed to read body file '{}'", file_path))?;
            new_body = Some(content);
        }
    }

    if title.is_some() || new_body.is_some() {
        let current_commit: CommitInfo = client
            .fetch_json(&format!("/changes/{}/revisions/current/commit", change))
            .await?;

        let new_message = compute_new_message(
            &current_commit.message,
            title.as_deref(),
            new_body.as_deref(),
        );

        let path = format!("/changes/{}/message", change);
        let payload = json!({ "message": new_message });
        client.put_json::<serde_json::Value>(&path, payload).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_new_message_both_updated() {
        let old = "Old Title\n\nOld body text.";
        let res = compute_new_message(old, Some("New Title"), Some("New body text."));
        assert_eq!(res, "New Title\n\nNew body text.\n");
    }

    #[test]
    fn test_compute_new_message_title_only() {
        let old = "Old Title\n\nOld body text.";
        let res = compute_new_message(old, Some("New Title"), None);
        assert_eq!(res, "New Title\n\nOld body text.\n");
    }

    #[test]
    fn test_compute_new_message_body_only() {
        let old = "Old Title\n\nOld body text.";
        let res = compute_new_message(old, None, Some("New body text."));
        assert_eq!(res, "Old Title\n\nNew body text.\n");
    }

    #[test]
    fn test_compute_new_message_empty_body() {
        let old = "Old Title\n\nOld body text.";
        let res = compute_new_message(old, None, Some(""));
        assert_eq!(res, "Old Title\n");
    }

    #[test]
    fn test_compute_new_message_no_old_body() {
        let old = "Old Title\n";
        let res = compute_new_message(old, None, Some("New body text."));
        assert_eq!(res, "Old Title\n\nNew body text.\n");
    }
}
