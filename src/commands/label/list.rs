use crate::client::GerritClient;
use crate::commands::repo::get_current_project_from_git;
use crate::models::LabelDefinitionInfo;
use anyhow::{Context, Result};

pub async fn execute(
    client: &GerritClient,
    _jq: &Option<String>,
    _json: &Option<String>,
    limit: &u32,
    order: &str,
    search: &Option<String>,
    _sort: &str,
    _template: &Option<String>,
    _web: &bool,
    repo: &Option<String>,
) -> Result<()> {
    let project = if let Some(r) = repo {
        r.clone()
    } else {
        get_current_project_from_git()?
    };

    let path = generate_list_path(&project);

    let mut labels: Vec<LabelDefinitionInfo> = client
        .fetch_json(&path)
        .await
        .context("Failed to list labels")?;

    // Filter by search string if provided
    if let Some(s) = search {
        let s_lower = s.to_lowercase();
        labels.retain(|l| {
            let name_match = l
                .name
                .as_deref()
                .unwrap_or("")
                .to_lowercase()
                .contains(&s_lower);
            let desc_match = l
                .description
                .as_deref()
                .unwrap_or("")
                .to_lowercase()
                .contains(&s_lower);
            name_match || desc_match
        });
    }

    // Sort (default to sorting by name since Gerrit API doesn't expose label creation time)
    labels.sort_by(|a, b| {
        let name_a = a.name.as_deref().unwrap_or("");
        let name_b = b.name.as_deref().unwrap_or("");
        if order == "desc" {
            name_b.cmp(name_a)
        } else {
            name_a.cmp(name_b)
        }
    });

    // Apply limit
    if *limit > 0 {
        labels.truncate(*limit as usize);
    }

    if labels.is_empty() {
        println!("No labels found in {}.", project);
        return Ok(());
    }

    for label in labels {
        let name = label.name.unwrap_or_else(|| "".to_string());
        let desc = label.description.unwrap_or_else(|| "".to_string());
        let clean_desc = desc.replace('\n', " ").replace('\r', "");
        println!("{}\t{}", name, clean_desc);
    }

    Ok(())
}

pub fn generate_list_path(project: &str) -> String {
    let encoded_project = urlencoding::encode(project);
    format!("/projects/{}/labels/", encoded_project)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_list_path() {
        assert_eq!(
            generate_list_path("my-project"),
            "/projects/my-project/labels/"
        );
        assert_eq!(
            generate_list_path("owner/my-project"),
            "/projects/owner%2Fmy-project/labels/"
        );
    }
}
