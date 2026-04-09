use crate::client::GerritClient;
use crate::models::SshKeyInfo;
use anyhow::{Context, Result};
use std::io::{self, Read};

pub async fn execute(
    client: &GerritClient,
    key_file: Option<String>,
    _title: Option<String>,
    _type_: String,
) -> Result<()> {
    let key_data = match key_file {
        Some(ref file) if file == "-" => {
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .context("Failed to read key from stdin")?;
            buffer
        }
        Some(file) => std::fs::read_to_string(&file)
            .with_context(|| format!("Failed to read key file '{}'", file))?,
        None => {
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .context("Failed to read key from stdin")?;
            buffer
        }
    };

    let response = client
        .request_builder(reqwest::Method::POST, "/a/accounts/self/sshkeys")
        .header(reqwest::header::CONTENT_TYPE, "text/plain")
        .body(key_data)
        .send()
        .await
        .context("Failed to send request")?;

    let status = response.status();
    let res = response.text().await?;

    if status == reqwest::StatusCode::UNAUTHORIZED {
        anyhow::bail!(
            "Authentication required (401). Check GERRIT_USERNAME, GERRIT_PASSWORD or ~/.gitcookies."
        );
    }
    if status == reqwest::StatusCode::FORBIDDEN {
        anyhow::bail!("Access forbidden (403). Ensure the user has correct permissions.");
    }
    if !status.is_success() {
        anyhow::bail!("Gerrit API error: {} - {}", status, res);
    }

    let json_str = res.strip_prefix(")]}'\n").unwrap_or(&res);
    let key_info: SshKeyInfo =
        serde_json::from_str(json_str).context("Failed to parse response")?;

    println!("Added SSH key with seq: {}", key_info.seq);

    Ok(())
}
