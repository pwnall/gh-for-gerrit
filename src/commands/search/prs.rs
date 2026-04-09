use crate::client::GerritClient;
use crate::models::{ChangeInfo, truncate};
use anyhow::Result;

pub async fn execute(client: &GerritClient, query: &str, limit: u32) -> Result<()> {
    let encoded_query = urlencoding::encode(query);
    let path = format!("/changes/?q={}&n={}", encoded_query, limit);
    let changes: Vec<ChangeInfo> = client.fetch_json(&path).await?;

    println!(
        "{:<10} {:<20} {:<15} {}",
        "NUMBER", "PROJECT", "BRANCH", "SUBJECT"
    );
    for change in changes {
        println!(
            "{:<10} {:<20} {:<15} {}",
            change._number,
            truncate(&change.project, 19),
            truncate(&change.branch, 14),
            truncate(&change.subject, 60)
        );
    }
    Ok(())
}
