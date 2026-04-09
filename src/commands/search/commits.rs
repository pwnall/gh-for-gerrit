use crate::client::GerritClient;
use crate::models::{ChangeDetail, truncate};
use anyhow::Result;

pub async fn execute(client: &GerritClient, query: &str, limit: u32) -> Result<()> {
    let mut search_query = query.to_string();
    if search_query.is_empty() {
        search_query = "status:open".to_string();
    }
    
    let encoded_query = urlencoding::encode(&search_query);
    let path = format!(
        "/changes/?q={}&n={}&o=CURRENT_REVISION&o=CURRENT_COMMIT",
        encoded_query, limit
    );
    let changes: Vec<ChangeDetail> = client.fetch_json(&path).await?;

    println!(
        "{:<20} {:<10} {:<20} {:<12} {}",
        "PROJECT", "COMMIT", "AUTHOR", "DATE", "SUBJECT"
    );
    for change in changes {
        let current_revision = match &change.current_revision {
            Some(rev) => rev,
            None => continue,
        };

        let revisions = match &change.revisions {
            Some(revs) => revs,
            None => continue,
        };

        let revision_info = match revisions.get(current_revision) {
            Some(info) => info,
            None => continue,
        };

        let commit_info = match &revision_info.commit {
            Some(info) => info,
            None => continue,
        };

        let author_name = commit_info
            .author
            .as_ref()
            .map(|a| a.name.as_str())
            .unwrap_or("");

        let date_str = commit_info
            .author
            .as_ref()
            .map(|a| {
                if a.date.len() >= 10 {
                    &a.date[..10]
                } else {
                    a.date.as_str()
                }
            })
            .unwrap_or("");

        let short_sha = if current_revision.len() >= 8 {
            &current_revision[..8]
        } else {
            current_revision.as_str()
        };

        println!(
            "{:<20} {:<10} {:<20} {:<12} {}",
            truncate(&change.project, 19),
            short_sha,
            truncate(author_name, 19),
            date_str,
            truncate(&commit_info.subject, 60)
        );
    }
    Ok(())
}
