use crate::client::GerritClient;
use crate::models::{ProjectInfo, truncate};
use anyhow::Result;

pub async fn execute(client: &GerritClient, query: &str, limit: u32) -> Result<()> {
    let encoded_query = urlencoding::encode(query);
    let path = format!("/projects/?query={}&limit={}", encoded_query, limit);
    let projects: Vec<ProjectInfo> = client.fetch_json(&path).await?;

    if projects.is_empty() {
        println!("No repositories found.");
        return Ok(());
    }

    for project in projects {
        let name = project.name.unwrap_or(project.id);
        let desc = project.description.unwrap_or_default();
        let state = project.state.unwrap_or_else(|| "ACTIVE".to_string());

        println!("{}", format_project_output(&name, &state, &desc));
    }
    Ok(())
}

pub fn format_project_output(name: &str, state: &str, description: &str) -> String {
    let clean_desc = description.replace('\n', " ").replace('\r', "");
    let archived_str = if state == "READ_ONLY" {
        " (Archived)"
    } else {
        ""
    };

    format!("{}{}\t{}", name, archived_str, truncate(&clean_desc, 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_project_output_active() {
        assert_eq!(
            format_project_output("TestRepo", "ACTIVE", "A simple test repo"),
            "TestRepo\tA simple test repo"
        );
    }

    #[test]
    fn test_format_project_output_archived() {
        assert_eq!(
            format_project_output("TestRepo", "READ_ONLY", "A simple test repo"),
            "TestRepo (Archived)\tA simple test repo"
        );
    }

    #[test]
    fn test_format_project_output_newlines() {
        assert_eq!(
            format_project_output("TestRepo", "ACTIVE", "Line 1\nLine 2\rLine 3"),
            "TestRepo\tLine 1 Line 2Line 3"
        );
    }

    #[test]
    fn test_format_project_output_truncate() {
        let long_desc = "A".repeat(100);
        let expected_desc = "A".repeat(60) + "…";
        assert_eq!(
            format_project_output("TestRepo", "ACTIVE", &long_desc),
            format!("TestRepo\t{}", expected_desc)
        );
    }
}
