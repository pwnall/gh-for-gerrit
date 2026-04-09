use crate::client::GerritClient;
use crate::models::SshKeyInfo;
use anyhow::Result;

pub async fn execute(client: &GerritClient) -> Result<()> {
    let url = "/a/accounts/self/sshkeys";
    let keys: Vec<SshKeyInfo> = client.fetch_json(url).await?;

    if keys.is_empty() {
        println!("No SSH keys found.");
        return Ok(());
    }

    for key_info in keys {
        let seq = key_info.seq;
        let algorithm = key_info.algorithm;
        let comment = key_info.comment.unwrap_or_default();
        let valid = if key_info.valid { "VALID" } else { "INVALID" };
        println!("{}\t{}\t{}\t{}", seq, algorithm, comment, valid);
    }

    Ok(())
}
