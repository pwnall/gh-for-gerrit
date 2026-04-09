use crate::client::GerritClient;
use crate::models::GpgKeyInfo;
use anyhow::Result;
use std::collections::BTreeMap;

pub async fn execute(client: &GerritClient) -> Result<()> {
    let url = "/a/accounts/self/gpgkeys";
    let keys: BTreeMap<String, GpgKeyInfo> = client.fetch_json(url).await?;

    if keys.is_empty() {
        println!("No GPG keys found.");
        return Ok(());
    }

    for (key_id, key_info) in keys {
        let status = key_info.status.unwrap_or_else(|| "UNKNOWN".to_string());
        let emails = key_info.user_ids.unwrap_or_default().join(", ");
        println!("{key_id}\t{status}\t{emails}");
    }

    Ok(())
}
