use crate::cli::SshKeyCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub mod add;
pub mod delete;
pub mod list;

pub async fn execute(client: &GerritClient, command: &SshKeyCommands) -> Result<()> {
    match command {
        SshKeyCommands::Add {
            key_file,
            title,
            type_,
        } => add::execute(client, key_file.clone(), title.clone(), type_.clone()).await,
        SshKeyCommands::Delete { key_id, yes } => {
            delete::execute(client, key_id.clone(), *yes).await
        }
        SshKeyCommands::List => list::execute(client).await,
    }
}
