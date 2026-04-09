use crate::client::GerritClient;
use crate::models::ChangeInfo;
use anyhow::{Context, Result};
use serde_json::json;

pub async fn execute(
    client: &GerritClient,
    change_id: &str,
    _delete_branch: bool,
    _merge: bool,
    _rebase: bool,
    _squash: bool,
    _admin: bool,
    _author_email: Option<String>,
    _auto: bool,
    _body: Option<String>,
    body_file: Option<String>,
    _disable_auto: bool,
    _match_head_commit: Option<String>,
    _subject: Option<String>,
) -> Result<()> {
    // Validate body_file if provided
    if let Some(file_path) = body_file {
        if file_path == "-" {
            let mut input = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)
                .context("Failed to read from stdin")?;
        } else {
            std::fs::read_to_string(&file_path)
                .with_context(|| format!("Failed to read body file '{}'", file_path))?;
        }
    }

    // For now, most of the Github-specific merge strategies and auto-merge
    // flags are ignored because Gerrit's submit behavior is determined by
    // project settings (Submit Type) and the Review process.

    let endpoint = format!("/a/changes/{}/submit", change_id);
    let input = json!({});

    let response = client
        .post_json(&endpoint, input)
        .await
        .context("Failed to submit change")?;

    let change: ChangeInfo = serde_json::from_value(response)
        .context("Failed to parse submit response")?;

    println!("✓ Merged change {} ({})", change._number, change.subject);

    Ok(())
}
