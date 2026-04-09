pub mod login;

use crate::cli::AuthCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &AuthCommands) -> Result<()> {
    match cmd {
        AuthCommands::Status => {
            if std::env::var("GERRIT_USERNAME").is_ok() && std::env::var("GERRIT_PASSWORD").is_ok()
            {
                println!("Logged in as {}", std::env::var("GERRIT_USERNAME").unwrap());
            } else {
                println!(
                    "Not logged in. Set GERRIT_USERNAME and GERRIT_PASSWORD environment variables."
                );
            }
            Ok(())
        }
        AuthCommands::Login {
            hostname,
            git_protocol,
            web,
            with_token,
            clipboard,
            insecure_storage,
            scopes,
            skip_ssh_key,
            help: _,
        } => {
            login::execute(
                client,
                hostname.clone(),
                git_protocol.clone(),
                *web,
                *with_token,
                *clipboard,
                *insecure_storage,
                scopes.clone(),
                *skip_ssh_key,
            )
            .await
        }
    }
}
