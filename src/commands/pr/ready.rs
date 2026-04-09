use crate::client::GerritClient;
use anyhow::Result;
use serde_json::json;

pub fn build_endpoint(change: &str, undo: bool) -> String {
    if undo {
        format!("/changes/{}/wip", change)
    } else {
        format!("/changes/{}/ready", change)
    }
}

pub async fn execute(client: &GerritClient, change: &str, undo: bool) -> Result<()> {
    let endpoint = build_endpoint(change, undo);

    let payload = json!({});
    let _response: serde_json::Value = client.post_json(&endpoint, payload).await?;

    let state = if undo { "draft" } else { "ready for review" };
    println!("Marked change {} as {}", change, state);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_endpoint_ready() {
        assert_eq!(build_endpoint("123", false), "/changes/123/ready");
    }

    #[test]
    fn test_build_endpoint_wip() {
        assert_eq!(build_endpoint("123", true), "/changes/123/wip");
    }
}
