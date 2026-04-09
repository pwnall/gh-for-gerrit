use crate::client::GerritClient;
use anyhow::Result;
use serde_json::json;

pub async fn execute(client: &GerritClient, name: &str) -> Result<()> {
    let path = format!("/projects/{}", urlencoding::encode(name));
    let body = json!({
        "create_empty_commit": true,
    });
    let _: serde_json::Value = client.put_json(&path, body).await?;
    println!("Successfully created project: {}", name);
    Ok(())
}
