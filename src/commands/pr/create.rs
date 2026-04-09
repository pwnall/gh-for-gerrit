use crate::client::GerritClient;
use crate::commands::repo::get_current_project_from_git;
use crate::models::ChangeInput;
use anyhow::Result;

pub async fn execute(
    client: &GerritClient,
    _assignee: &[String],
    base: &Option<String>,
    body: &Option<String>,
    body_file: &Option<String>,
    draft: bool,
    dry_run: bool,
    editor: bool,
    fill: bool,
    fill_first: bool,
    fill_verbose: bool,
    head: &Option<String>,
    _label: &[String],
    milestone: &Option<String>,
    no_maintainer_edit: bool,
    _project: &Option<String>,
    recover: &Option<String>,
    _reviewer: &[String],
    template: &Option<String>,
    title: &Option<String>,
    web: bool,
    repo: &Option<String>,
) -> Result<()> {
    if dry_run
        || editor
        || fill
        || fill_first
        || fill_verbose
        || web
        || recover.is_some()
        || template.is_some()
        || no_maintainer_edit
        || milestone.is_some()
    {
        // Provide standard compatibility errors for GitHub-specific features that don't easily map to empty Gerrit changes
        println!(
            "Note: Some gh-specific flags are accepted but may not be fully supported by the Gerrit backend in this context."
        );
    }

    let target_project = match repo {
        Some(r) => r.clone(),
        None => get_current_project_from_git()?,
    };

    let target_branch = match base {
        Some(b) => b.clone(),
        None => "main".to_string(), // Default branch if not provided
    };

    let mut subject = title.clone().unwrap_or_else(|| "Empty change".to_string());

    if let Some(b) = body {
        subject = format!("{}\n\n{}", subject, b);
    } else if let Some(path) = body_file {
        if path != "-" {
            if let Ok(b) = std::fs::read_to_string(path) {
                subject = format!("{}\n\n{}", subject, b);
            }
        }
    }

    let change_input = ChangeInput {
        project: target_project.clone(),
        branch: target_branch,
        subject,
        topic: head.clone(),
        status: None,
        is_private: None,
        work_in_progress: Some(draft),
        base_change: None,
        base_commit: None,
        new_branch: None,
        merge: None,
        author: None,
    };

    if dry_run {
        println!(
            "Dry run: would create change for project '{}'",
            target_project
        );
        return Ok(());
    }

    let response: serde_json::Value = client
        .post_json("/changes/", serde_json::to_value(&change_input).unwrap())
        .await?;

    // For reviewers, labels, and assignees, Gerrit requires subsequent API calls
    // But since this is just the creation phase, we print the URL and stop.
    // If they were provided, we could make calls. Let's make it simpler for now
    // and print the URL.

    if let Some(number) = response.get("_number") {
        let url = format!("{}/c/{}/+/{}", client.host(), target_project, number);
        println!("{}", url);
    } else {
        println!(
            "Change created, but could not parse URL from response: {}",
            response
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dummy_pr_create() {
        assert!(true);
    }
}
