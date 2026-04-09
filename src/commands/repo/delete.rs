use crate::client::GerritClient;
use crate::commands::repo::get_current_project_from_git;
use anyhow::Result;

pub fn generate_delete_path(repo_name: &str) -> String {
    let encoded_repo_name = urlencoding::encode(repo_name);
    format!("/projects/{}", encoded_repo_name)
}

pub async fn execute(client: &GerritClient, repository: &Option<String>, yes: bool) -> Result<()> {
    let repo_name = if let Some(repo) = repository {
        repo.clone()
    } else {
        get_current_project_from_git()?
            .ok_or_else(|| anyhow::anyhow!("Could not infer repository name from git remote. Please run inside a git repository or pass the repository name."))?
    };

    if !yes {
        println!("? Type {} to confirm deletion: ", repo_name);
        
        // Ensure prompt is displayed
        use std::io::Write;
        std::io::stdout().flush()?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        if input.trim() != repo_name {
            anyhow::bail!("Deletion cancelled.");
        }
    }

    let path = generate_delete_path(&repo_name);
    
    // We expect an empty response or possibly 204 No Content. 
    // delete_json attempts to parse the response, but it returns Ok(null) if empty.
    let _: serde_json::Value = client.delete_json(&path).await?;

    println!("✓ Deleted repository {}", repo_name);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_delete_path() {
        assert_eq!(generate_delete_path("my-repo"), "/projects/my-repo");
        assert_eq!(generate_delete_path("owner/my-repo"), "/projects/owner%2Fmy-repo");
    }
}
