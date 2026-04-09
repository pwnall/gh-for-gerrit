pub mod add;
pub mod delete;
pub mod list;

use crate::cli::GpgKeyCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, command: &GpgKeyCommands) -> Result<()> {
    match command {
        GpgKeyCommands::Add { key_file, title } => {
            add::execute(client, key_file.as_deref(), title.as_deref()).await
        }
        GpgKeyCommands::Delete { key_id, yes } => delete::execute(client, key_id, *yes).await,
        GpgKeyCommands::List => list::execute(client).await,
    }
}
