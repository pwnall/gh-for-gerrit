use crate::client::GerritClient;
use anyhow::{Context, Result};
use std::io::{self, Write};

pub async fn execute(client: &GerritClient, key_id: &str, yes: bool) -> Result<()> {
    if !yes {
        print!(
            "Are you sure you want to delete GPG key '{}'? [y/N] ",
            key_id
        );
        io::stdout().flush().context("Failed to flush stdout")?;

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .context("Failed to read stdin")?;

        if !input.trim().eq_ignore_ascii_case("y") && !input.trim().eq_ignore_ascii_case("yes") {
            println!("Deletion cancelled.");
            return Ok(());
        }
    }

    let url = format!("/a/accounts/self/gpgkeys/{}", urlencoding::encode(key_id));
    client.delete_json::<serde_json::Value>(&url).await?;

    println!("GPG key '{}' deleted.", key_id);
    Ok(())
}
