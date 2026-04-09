use crate::cli::RepoCommands;
use crate::client::GerritClient;
use anyhow::{Context, Result};
use super::get_current_project_from_git;

pub async fn execute(client: &GerritClient, cmd: &RepoCommands) -> Result<()> {
    let RepoCommands::Unarchive { repository, yes } = cmd else {
        unreachable!()
    };

    let project_name = if let Some(repo) = repository {
        repo.clone()
    } else {
        get_current_project_from_git()
            .context("No repository provided and could not infer from current git repository")?
    };

    if !yes {
        println!(
            "Are you sure you want to unarchive the repository '{}'? (y/N)",
            project_name
        );
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        if input.trim().to_lowercase() != "y" {
            println!("Cancelled.");
            return Ok(());
        }
    }

    let encoded_project = urlencoding::encode(&project_name);
    let path = format!("/projects/{}/config", encoded_project);
    
    let payload = serde_json::json!({
        "state": "ACTIVE"
    });

    client
        .put_json::<serde_json::Value>(&path, payload)
        .await
        .with_context(|| format!("Failed to unarchive project {}", project_name))?;

    println!("Unarchived repository {}", project_name);

    Ok(())
}
