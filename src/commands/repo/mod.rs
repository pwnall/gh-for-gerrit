pub mod archive;
pub mod clone;
pub mod create;
pub mod delete;
pub mod edit;
pub mod list;
pub mod unarchive;
pub mod view;

use crate::cli::RepoCommands;
use crate::client::GerritClient;
use anyhow::{Context, Result};
use std::process::Command;

pub fn extract_project_name(url: &str) -> Result<String> {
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

pub fn get_current_project_from_git() -> Result<String> {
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
    match cmd {
        RepoCommands::Archive { .. } => archive::execute(client, cmd).await,
        RepoCommands::Clone { .. } => clone::execute(client, cmd).await,
        RepoCommands::Create { name } => create::execute(client, name).await,
        RepoCommands::Delete { repository, yes } => delete::execute(client, repository, *yes).await,
        RepoCommands::Edit { .. } => edit::execute(client, cmd).await,
        RepoCommands::List { .. } => list::execute(client, cmd).await,
        RepoCommands::Unarchive { .. } => unarchive::execute(client, cmd).await,
        RepoCommands::View { .. } => view::execute(client, cmd).await,
    }
}

#[cfg(test)]
mod tests {
    use super::extract_project_name;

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
