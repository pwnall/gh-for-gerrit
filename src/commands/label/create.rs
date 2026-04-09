use crate::client::GerritClient;
use crate::commands::repo::get_current_project_from_git;
use anyhow::{Context, Result};
use serde_json::json;

pub async fn execute(
    client: &GerritClient,
    name: &str,
    _color: &Option<String>,
    description: &Option<String>,
    force: bool,
    repo: &Option<String>,
) -> Result<()> {
    let project = if let Some(r) = repo {
        r.clone()
    } else {
        get_current_project_from_git()?
    };

    let encoded_project = urlencoding::encode(&project);
    let encoded_label = urlencoding::encode(name);
    let path = generate_create_path(&project, name);

    // If force is false, we need to make sure the label doesn't exist yet
    if !force {
        let exists = client.fetch_raw(&path).await.is_ok();
        if exists {
            anyhow::bail!(
                "Label '{}' already exists in project '{}'. Use --force to update.",
                name,
                project
            );
        }
    }

    let mut body = serde_json::Map::new();
    body.insert(
        "commit_message".to_string(),
        json!(format!("Create/Update label {}", name)),
    );
    if let Some(desc) = description {
        body.insert("description".to_string(), json!(desc));
    }

    // Gerrit requires 'values' for new labels
    let mut values = serde_json::Map::new();
    values.insert(" 0".to_string(), json!("No score"));
    values.insert("-1".to_string(), json!("Needs improvements"));
    values.insert("+1".to_string(), json!("Approved"));
    body.insert("values".to_string(), json!(values));

    let _res: serde_json::Value = client
        .put_json(&path, serde_json::Value::Object(body))
        .await
        .context("Failed to create/update label")?;

    println!("✓ Created label {} in {}", name, project);

    Ok(())
}

pub fn generate_create_path(project: &str, label: &str) -> String {
    let encoded_project = urlencoding::encode(project);
    let encoded_label = urlencoding::encode(label);
    format!("/projects/{}/labels/{}", encoded_project, encoded_label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_create_path() {
        assert_eq!(
            generate_create_path("my-project", "My-Label"),
            "/projects/my-project/labels/My-Label"
        );
        assert_eq!(
            generate_create_path("owner/my-project", "My/Label"),
            "/projects/owner%2Fmy-project/labels/My%2FLabel"
        );
    }
}
