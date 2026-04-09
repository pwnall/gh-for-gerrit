use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, change: &str) -> Result<()> {
    let url = format!("{}/c/{}", client.host(), change);
    println!("Opening {} in your browser.", url);
    webbrowser::open(&url)?;
    Ok(())
}
