pub mod commits;
pub mod prs;
pub mod repos;

use crate::cli::SearchCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &SearchCommands) -> Result<()> {
    match cmd {
        SearchCommands::Prs { query, limit } => prs::execute(client, query, *limit).await,
        SearchCommands::Commits { query, limit } => commits::execute(client, query, *limit).await,
        SearchCommands::Repos { query, limit } => repos::execute(client, query, *limit).await,
    }
}
