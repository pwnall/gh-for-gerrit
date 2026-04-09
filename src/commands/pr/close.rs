use crate::client::GerritClient;
use crate::models::ChangeInfo;
use anyhow::{Context, Result};
use serde_json::json;

pub fn build_endpoint(change: &str) -> String {
    format!("/changes/{}/abandon", change)
}

pub async fn execute(
    client: &GerritClient,
    change_id: &str,
    comment: Option<String>,
    _delete_branch: bool,
) -> Result<()> {
    let endpoint = build_endpoint(change_id);

    let mut payload = serde_json::Map::new();
    if let Some(msg) = comment {
        payload.insert("message".to_string(), json!(msg));
    }
    
    let response: serde_json::Value = client
        .post_json(&endpoint, json!(payload))
        .await
        .context("Failed to abandon change")?;

    let change: ChangeInfo =
        serde_json::from_value(response).context("Failed to parse abandon response")?;

    println!("✓ Closed change {} ({})", change._number, change.subject);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_endpoint() {
        assert_eq!(build_endpoint("123"), "/changes/123/abandon");
    }
}
