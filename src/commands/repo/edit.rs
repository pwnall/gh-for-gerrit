use super::get_current_project_from_git;
use crate::cli::RepoCommands;
use crate::client::GerritClient;
use anyhow::{Context, Result};

#[derive(serde::Serialize)]
struct ProjectDescriptionInput {
    description: String,
    commit_message: Option<String>,
}

#[derive(serde::Serialize)]
struct HeadInput {
    #[serde(rename = "ref")]
    ref_: String,
}

pub async fn execute(client: &GerritClient, cmd: &RepoCommands) -> Result<()> {
    let RepoCommands::Edit {
        repository,
        description,
        default_branch,
    } = cmd
    else {
        unreachable!()
    };

    let project_name = if let Some(repo) = repository {
        repo.clone()
    } else {
        get_current_project_from_git()
            .context("No repository provided and could not infer from current git repository")?
    };

    let encoded_project = urlencoding::encode(&project_name);

    if description.is_none() && default_branch.is_none() {
        println!("No changes requested.");
        return Ok(());
    }

    if let Some(desc) = description {
        let path = format!("/projects/{}/description", encoded_project);
        let input = ProjectDescriptionInput {
            description: desc.clone(),
            commit_message: Some("Update project description".to_string()),
        };
        let _: String = client
            .put_json(&path, serde_json::to_value(&input).unwrap())
            .await
            .with_context(|| {
                format!("Failed to update description for project {}", project_name)
            })?;
        println!("Updated description for project {}", project_name);
    }

    if let Some(branch) = default_branch {
        let path = format!("/projects/{}/HEAD", encoded_project);
        let input = HeadInput {
            ref_: branch.clone(),
        };
        let _: String = client
            .put_json(&path, serde_json::to_value(&input).unwrap())
            .await
            .with_context(|| {
                format!(
                    "Failed to update default branch for project {}",
                    project_name
                )
            })?;
        println!("Updated default branch for project {}", project_name);
    }

    Ok(())
}
