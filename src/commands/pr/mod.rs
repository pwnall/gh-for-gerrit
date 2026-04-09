pub mod list;
pub mod view;

use crate::cli::PrCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &PrCommands) -> Result<()> {
    match cmd {
        PrCommands::List { limit } => list::execute(client, *limit).await,
        PrCommands::View { change } => view::execute(client, change).await,
    }
}
