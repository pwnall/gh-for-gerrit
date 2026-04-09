pub mod checkout;
pub mod diff;
pub mod edit;
pub mod list;
pub mod review;
pub mod view;

use crate::cli::PrCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &PrCommands) -> Result<()> {
    match cmd {
        PrCommands::List { limit } => list::execute(client, *limit).await,
        PrCommands::View { change } => view::execute(client, change).await,
        PrCommands::Diff {
            change,
            color,
            exclude,
            name_only,
            patch,
            web,
        } => diff::execute(client, change, color.clone(), exclude, *name_only, *patch, *web).await,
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
        PrCommands::Edit {
            change,
            add_assignee,
            add_label,
            add_reviewer,
            base,
            body,
            body_file,
            remove_assignee,
            remove_label,
            remove_reviewer,
            title,
        } => {
            edit::execute(
                client,
                change,
                add_assignee,
                add_label,
                add_reviewer,
                base,
                body,
                body_file,
                remove_assignee,
                remove_label,
                remove_reviewer,
                title,
            )
            .await
        }
    }
}
