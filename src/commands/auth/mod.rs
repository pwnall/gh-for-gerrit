use crate::cli::AuthCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(_client: &GerritClient, cmd: &AuthCommands) -> Result<()> {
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
    }
}
