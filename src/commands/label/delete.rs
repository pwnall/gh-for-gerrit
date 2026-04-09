use crate::client::GerritClient;
use crate::commands::repo::get_current_project_from_git;
use anyhow::{Context, Result};

pub fn generate_delete_path(project: &str, label: &str) -> String {
    let encoded_project = urlencoding::encode(project);
    let encoded_label = urlencoding::encode(label);
    format!("/projects/{}/labels/{}", encoded_project, encoded_label)
}

pub async fn execute(
    client: &GerritClient,
    name: &str,
    yes: bool,
    repo: &Option<String>,
) -> Result<()> {
    let project = if let Some(r) = repo {
        r.clone()
    } else {
        get_current_project_from_git()?
    };

    if !yes {
        println!("? Type {} to confirm deletion: ", name);

        // Ensure prompt is displayed
        use std::io::Write;
        std::io::stdout().flush()?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        if input.trim() != name {
            anyhow::bail!("Deletion cancelled.");
        }
    }

    let path = generate_delete_path(&project, name);

    let _: serde_json::Value = client
        .delete_json(&path)
        .await
        .context("Failed to delete label")?;

    println!("✓ Deleted label {} from {}", name, project);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_delete_path() {
        assert_eq!(
            generate_delete_path("my-project", "My-Label"),
            "/projects/my-project/labels/My-Label"
        );
        assert_eq!(
            generate_delete_path("owner/my-project", "My/Label"),
            "/projects/owner%2Fmy-project/labels/My%2FLabel"
        );
    }
}
