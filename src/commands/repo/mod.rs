pub mod create;

use crate::cli::RepoCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &RepoCommands) -> Result<()> {
    match cmd {
        RepoCommands::Create { name } => create::execute(client, name).await,
    }
}
