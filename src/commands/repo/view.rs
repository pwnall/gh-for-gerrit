use crate::cli::RepoCommands;
use crate::client::GerritClient;
use crate::models::ProjectInfo;
use anyhow::{Context, Result};
use std::process::Command;

fn extract_project_name(url: &str) -> Result<String> {
    let mut project = url;

    // Handle http(s):// and ssh:// prefixes
    if project.starts_with("http://")
        || project.starts_with("https://")
        || project.starts_with("ssh://")
    {
        if let Some(slash_idx) = project.find("://") {
            let after_scheme = &project[slash_idx + 3..];
            if let Some(path_slash_idx) = after_scheme.find('/') {
                project = &after_scheme[path_slash_idx + 1..];
            } else {
                anyhow::bail!("Could not parse project name from URL: {}", url);
            }
        }
    } else if let Some(colon_idx) = project.find(':') {
        // Handle git@github.com:owner/repo.git style
        project = &project[colon_idx + 1..];
    } else {
        anyhow::bail!("Could not parse project name from URL: {}", url);
    }

    if project.ends_with(".git") {
        project = &project[..project.len() - 4];
    }

    // Sometimes URLs have a trailing slash
    if project.ends_with('/') {
        project = &project[..project.len() - 1];
    }

    // In Gerrit, the `/a/` prefix is used for authenticated REST/git operations.
    // E.g. https://gerrit-review.googlesource.com/a/gerrit
    if let Some(stripped) = project.strip_prefix("a/") {
        project = stripped;
    }

    Ok(project.to_string())
}

fn get_current_project_from_git() -> Result<String> {
    let output = Command::new("git")
        .args(["config", "--get", "remote.origin.url"])
        .output()
        .context("Failed to execute git")?;

    if !output.status.success() {
        anyhow::bail!("Failed to get remote.origin.url from git config");
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    extract_project_name(&url)
}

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
    use super::*;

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
