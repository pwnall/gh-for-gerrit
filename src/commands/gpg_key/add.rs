use crate::client::GerritClient;
use crate::models::GpgKeyInfo;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::io::{self, Read};

pub async fn execute(
    client: &GerritClient,
    key_file: Option<&str>,
    _title: Option<&str>,
) -> Result<()> {
    let key_data = match key_file {
        Some("-") | None => {
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .context("Failed to read key from stdin")?;
            buffer
        }
        Some(file) => std::fs::read_to_string(file)
            .with_context(|| format!("Failed to read key file '{}'", file))?,
    };

    let url = "/a/accounts/self/gpgkeys";

    let body = serde_json::json!({
        "add": [key_data]
    });

    let keys: BTreeMap<String, GpgKeyInfo> = client.post_json(url, body).await?;

    // The response is the map of created keys
    for key_id in keys.keys() {
        println!("Added GPG key: {}", key_id);
    }

    if keys.is_empty() {
        println!("No keys added. Key might already exist or be invalid.");
    }

    Ok(())
}
