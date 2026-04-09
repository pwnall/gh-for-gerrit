use crate::client::GerritClient;
use crate::models::ChangeDetail;
use anyhow::Result;

pub async fn execute(client: &GerritClient, change: &str) -> Result<()> {
    let path = format!("/changes/{}/detail", change);
    let detail: ChangeDetail = client.fetch_json(&path).await?;

    println!("Change: {}", detail._number);
    println!("ID: {}", detail.id);
    println!("Project: {}", detail.project);
    println!("Branch: {}", detail.branch);
    println!("Status: {}", detail.status);
    println!("Subject: {}", detail.subject);
    if let Some(rev) = detail.current_revision {
        println!("Current Revision: {}", rev);
    }
    Ok(())
}
