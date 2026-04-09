use crate::cli::RepoCommands;
use crate::client::GerritClient;
use crate::models::ProjectInfo;
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::Command;

pub async fn execute(client: &GerritClient, cmd: &RepoCommands) -> Result<()> {
    let (repository, directory, _, _, gitflags) = match cmd {
        RepoCommands::Clone {
            repository,
            directory,
            no_upstream,
            upstream_remote_name,
            gitflags,
        } => (
            repository,
            directory,
            no_upstream,
            upstream_remote_name,
            gitflags,
        ),
        _ => unreachable!(),
    };

    let project_name = urlencoding::encode(repository);
    let path = format!("/projects/{}", project_name);

    // Verify project exists
    let _: ProjectInfo = client
        .fetch_json(&path)
        .await
        .context(format!("Failed to find repository {}", repository))?;

    // Construct the clone URL
    let host = client.host();
    let git_url = format!("{}/a/{}", host, repository);

    let mut git_cmd = Command::new("git");
    git_cmd.env("GIT_TERMINAL_PROMPT", "0");
    git_cmd.arg("-c");
    git_cmd.arg("credential.helper=");

    // Add cookie file config if available
    let cookie_file = std::env::var("GIT_COOKIES_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home).join(".gitcookies")
        });

    if cookie_file.exists() {
        git_cmd.arg("-c");
        git_cmd.arg(format!("http.cookiefile={}", cookie_file.display()));
    }

    git_cmd.arg("clone");
    git_cmd.arg(&git_url);

    if let Some(dir) = directory {
        git_cmd.arg(dir);
    }

    if !gitflags.is_empty() {
        git_cmd.args(gitflags);
    }

    let output = git_cmd.output().context("Failed to execute git clone")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("git clone failed: {}", stderr);
    }

    Ok(())
}
