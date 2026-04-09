use super::get_current_project_from_git;
use crate::cli::RepoCommands;
use crate::client::GerritClient;
use crate::models::ProjectInfo;
use anyhow::{Context, Result};

pub async fn execute(client: &GerritClient, cmd: &RepoCommands) -> Result<()> {
    let RepoCommands::View {
        repository,
        branch,
        web,
        jq: _,
        json: _,
        template: _,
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

    if *web {
        let url = format!("{}/admin/repos/{}", client.host(), project_name);
        println!("Opening {} in your browser.", url);
        webbrowser::open(&url)?;
        return Ok(());
    }

    let encoded_project = urlencoding::encode(&project_name);
    let path = format!("/projects/{}", encoded_project);
    let project: ProjectInfo = client
        .fetch_json(&path)
        .await
        .with_context(|| format!("Failed to fetch project {}", project_name))?;

    let name = project.name.unwrap_or(project_name.clone());
    let desc = project.description.unwrap_or_else(|| "".to_string());
    let state = project.state.unwrap_or_else(|| "ACTIVE".to_string());

    println!("{}", name);
    if state == "READ_ONLY" {
        println!("State: Archived");
    }

    if !desc.is_empty() {
        println!("\n{}", desc);
    }

    // If branch is provided, we could verify it or show something, but
    // standard `gh repo view --branch` would show the README of that branch.
    // For Gerrit, getting README is non-standard. We'll just print that we're viewing the branch if requested.
    if let Some(b) = branch {
        println!("\nBranch: {}", b);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::extract_project_name;

    #[test]
    fn test_extract_project_name() {
        assert_eq!(
            extract_project_name("https://gerrit-review.googlesource.com/gerrit").unwrap(),
            "gerrit"
        );
        assert_eq!(
            extract_project_name("ssh://user@gerrit-review.googlesource.com:29418/gerrit.git")
                .unwrap(),
            "gerrit"
        );
        assert_eq!(
            extract_project_name("https://github.com/cli/cli.git").unwrap(),
            "cli/cli"
        );
        assert_eq!(
            extract_project_name("git@github.com:cli/cli.git").unwrap(),
            "cli/cli"
        );
        assert_eq!(
            extract_project_name("gerrit").unwrap_err().to_string(),
            "Could not parse project name from URL: gerrit"
        );
        assert_eq!(
            extract_project_name("https://android.googlesource.com/platform/frameworks/base")
                .unwrap(),
            "platform/frameworks/base"
        );
        assert_eq!(
            extract_project_name("https://android.googlesource.com/a/platform/frameworks/base/")
                .unwrap(),
            "platform/frameworks/base"
        );
    }
}
