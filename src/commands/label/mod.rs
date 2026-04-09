pub mod clone;
pub mod create;
pub mod delete;
pub mod edit;
pub mod list;

use crate::cli::LabelCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &LabelCommands) -> Result<()> {
    match cmd {
        LabelCommands::Clone {
            source_repository,
            force,
            repo,
        } => clone::execute(client, source_repository, *force, repo).await,
        LabelCommands::Create {
            name,
            color,
            description,
            force,
            repo,
        } => create::execute(client, name, color, description, *force, repo).await,
        LabelCommands::Edit {
            name,
            color,
            description,
            new_name,
            repo,
        } => edit::execute(client, name, color, description, new_name, repo).await,
        LabelCommands::List {
            jq,
            json,
            limit,
            order,
            search,
            sort,
            template,
            web,
            repo,
        } => {
            list::execute(
                client, jq, json, limit, order, search, sort, template, web, repo,
            )
            .await
        }
        LabelCommands::Delete { name, yes, repo } => {
            delete::execute(client, name, *yes, repo).await
        }
    }
}
