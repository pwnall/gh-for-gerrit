pub mod list;
pub mod view;
pub mod checkout;
pub mod review;

use crate::cli::PrCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &PrCommands) -> Result<()> {
    match cmd {
        PrCommands::List { limit } => list::execute(client, *limit).await,
        PrCommands::View { change } => view::execute(client, change).await,
        PrCommands::Checkout {
            change,
            branch,
            detach,
            force,
            recurse_submodules,
        } => {
            checkout::execute(
                client,
                change,
                branch.clone(),
                *detach,
                *force,
                *recurse_submodules,
            )
            .await
        }
        PrCommands::Review {
            change,
            approve,
            body,
            body_file,
            comment,
            request_changes,
        } => {
            review::execute(
                client,
                change,
                *approve,
                body.clone(),
                body_file.clone(),
                *comment,
                *request_changes,
            )
            .await
        }
    }
}
