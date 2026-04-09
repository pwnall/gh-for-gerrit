use anyhow::Result;
use serde_json::json;

use crate::client::GerritClient;

pub fn build_endpoint(change: &str) -> String {
    format!("/changes/{}/rebase", change)
}

pub async fn execute(client: &GerritClient, change: &str, _rebase: bool) -> Result<()> {
    // In Gerrit, update-branch is essentially always a rebase. 
    // We send an empty RebaseInput to rebase on top of the latest target branch.
    let path = build_endpoint(change);
    let payload = json!({});

    // The API responds with ChangeInfo. 
    let _response: serde_json::Value = client.post_json(&path, payload).await?;

    println!("Successfully rebased change {}", change);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_endpoint() {
        assert_eq!(build_endpoint("123"), "/changes/123/rebase");
    }
}
