use crate::client::GerritClient;
use crate::models::{ChangeInfo, truncate};
use anyhow::Result;

pub async fn execute(client: &GerritClient, limit: u32) -> Result<()> {
    let path = format!("/changes/?q=status:open&n={}", limit);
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
