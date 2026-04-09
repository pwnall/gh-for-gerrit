use crate::cli::RepoCommands;
use crate::client::GerritClient;
use crate::models::{ProjectInfo, truncate};
use anyhow::Result;
use std::collections::BTreeMap;

pub async fn execute(client: &GerritClient, cmd: &RepoCommands) -> Result<()> {
    let RepoCommands::List {
        limit,
        archived,
        no_archived,
        owner,
        // Ignored advanced formatting / unsupported filtering flags
        fork: _,
        jq: _,
        json: _,
        language: _,
        source: _,
        template: _,
        topic: _,
        visibility: _,
    } = cmd
    else {
        unreachable!()
    };

    let mut query_params = vec![
        ("d".to_string(), "1".to_string()),
        ("n".to_string(), limit.to_string()),
    ];

    if *archived {
        query_params.push(("state".to_string(), "READ_ONLY".to_string()));
    } else if *no_archived {
        query_params.push(("state".to_string(), "ACTIVE".to_string()));
    }

    if let Some(o) = owner {
        query_params.push(("p".to_string(), o.to_string()));
    }

    let query_string = query_params
        .into_iter()
        .map(|(k, v)| format!("{}={}", k, urlencoding::encode(&v)))
        .collect::<Vec<_>>()
        .join("&");

    let path = format!("/projects/?{}", query_string);
    let projects: BTreeMap<String, ProjectInfo> = client.fetch_json(&path).await?;

    if projects.is_empty() {
        println!("No projects found.");
        return Ok(());
    }

    for (name, project) in projects {
        let desc = project.description.unwrap_or_else(|| "".to_string());
        // Clean up newlines in descriptions for table output
        let clean_desc = desc.replace('\n', " ").replace('\r', "");

        let state = project.state.unwrap_or_else(|| "ACTIVE".to_string());
        let archived_str = if state == "READ_ONLY" {
            " (Archived)"
        } else {
            ""
        };

        println!("{}{}\t{}", name, archived_str, truncate(&clean_desc, 60));
    }

    Ok(())
}
