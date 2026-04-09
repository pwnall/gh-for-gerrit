use crate::client::GerritClient;
use crate::commands::repo::get_current_project_from_git;
use anyhow::{Context, Result};
use serde_json::json;

pub async fn execute(
    client: &GerritClient,
    name: &str,
    _color: &Option<String>,
    description: &Option<String>,
    new_name: &Option<String>,
    repo: &Option<String>,
) -> Result<()> {
    let project = if let Some(r) = repo {
        r.clone()
    } else {
        get_current_project_from_git()?
    };

    let path = generate_edit_path(&project, name);

    let mut body = serde_json::Map::new();
    body.insert(
        "commit_message".to_string(),
        json!(format!("Edit label {}", name)),
    );

    let mut updated = false;

    if let Some(desc) = description {
        body.insert("description".to_string(), json!(desc));
        updated = true;
    }

    if let Some(n) = new_name {
        body.insert("name".to_string(), json!(n));
        updated = true;
    }

    if !updated {
        println!("No changes provided for label {}", name);
        return Ok(());
    }

    let _res: serde_json::Value = client
        .put_json(&path, serde_json::Value::Object(body))
        .await
        .context("Failed to edit label")?;

    let final_name = new_name.as_deref().unwrap_or(name);
    println!("✓ Edited label {} in {}", final_name, project);

    Ok(())
}

pub fn generate_edit_path(project: &str, label: &str) -> String {
    let encoded_project = urlencoding::encode(project);
    let encoded_label = urlencoding::encode(label);
    format!("/projects/{}/labels/{}", encoded_project, encoded_label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_edit_path() {
        assert_eq!(
            generate_edit_path("my-project", "My-Label"),
            "/projects/my-project/labels/My-Label"
        );
        assert_eq!(
            generate_edit_path("owner/my-project", "My/Label"),
            "/projects/owner%2Fmy-project/labels/My%2FLabel"
        );
    }
}
