#![forbid(unsafe_code)]

mod cli;
mod client;
mod commands;
mod models;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use client::GerritClient;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = GerritClient::new(cli.host);

    match &cli.command {
        Commands::Pr { pr_command } => commands::pr::execute(&client, pr_command).await?,
        Commands::SshKey { ssh_key_command } => {
            commands::ssh_key::execute(&client, ssh_key_command).await?
        }
        Commands::GpgKey { gpg_key_command } => {
            commands::gpg_key::execute(&client, gpg_key_command).await?
        }
        Commands::Browse { change } => commands::browse::execute(&client, change).await?,
        Commands::Search { search_command } => {
            commands::search::execute(&client, search_command).await?
        }
        Commands::Repo { repo_command } => commands::repo::execute(&client, repo_command).await?,
        Commands::Auth { auth_command } => commands::auth::execute(&client, auth_command).await?,
        Commands::Label { label_command } => {
            commands::label::execute(&client, label_command).await?
        }
        Commands::Api {
            endpoint,
            field,
            header,
            hostname,
            include,
            input,
            method,
            raw_field,
            cache,
            jq,
            paginate,
            preview,
            silent,
            slurp,
            template,
            verbose,
        } => {
            commands::api::execute(
                &client,
                endpoint,
                field,
                header,
                hostname,
                *include,
                input,
                method.as_deref(),
                raw_field,
                cache,
                jq,
                *paginate,
                preview,
                *silent,
                *slurp,
                template,
                *verbose,
            )
            .await?
        }
    }

    Ok(())
}
