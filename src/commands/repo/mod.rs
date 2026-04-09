pub mod create;
pub mod list;
pub mod view;

use crate::cli::RepoCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &RepoCommands) -> Result<()> {
    match cmd {
        RepoCommands::Create { name } => create::execute(client, name).await,
        RepoCommands::List { .. } => list::execute(client, cmd).await,
        RepoCommands::View { .. } => view::execute(client, cmd).await,
    }
}
