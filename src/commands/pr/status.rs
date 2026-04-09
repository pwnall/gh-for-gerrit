use crate::client::GerritClient;
use crate::models::{ChangeInfo, truncate};
use anyhow::Result;

pub async fn execute(client: &GerritClient, conflict_status: bool) -> Result<()> {
    let created_path = "/changes/?q=owner:self+status:open";
    let created: Vec<ChangeInfo> = client.fetch_json(created_path).await?;

    let review_path = "/changes/?q=reviewer:self+status:open+-owner:self";
    let review: Vec<ChangeInfo> = client.fetch_json(review_path).await?;

    println!("Relevant changes\n");

    println!("Created by you");
    if created.is_empty() {
        println!("  You have no open changes");
    } else {
        for change in created {
            print_change(client, &change, conflict_status).await?;
        }
    }
    println!();

    println!("Requesting a code review from you");
    if review.is_empty() {
        println!("  You have no changes requesting your review");
    } else {
        for change in review {
            print_change(client, &change, conflict_status).await?;
        }
    }

    Ok(())
}

async fn print_change(
    client: &GerritClient,
    change: &ChangeInfo,
    conflict_status: bool,
) -> Result<()> {
    let mut conflict_text = String::new();

    if conflict_status {
        // If conflict_status is requested, we might need to fetch the individual change
        // to get the `mergeable` field if it's not present in the list response.
        let mergeable = if let Some(m) = change.mergeable {
            Some(m)
        } else {
            // Fetch detailed change info
            let detail_path = format!("/changes/{}", change.id);
            let detail: std::result::Result<crate::models::ChangeDetail, _> =
                client.fetch_json(&detail_path).await;
            match detail {
                Ok(d) => d.mergeable,
                Err(_) => None,
            }
        };

        conflict_text = match mergeable {
            Some(true) => " [MERGEABLE]".to_string(),
            Some(false) => " [CONFLICT]".to_string(),
            None => " [UNKNOWN]".to_string(),
        };
    }

    println!(
        "  #{:<8} {:<50} [{:<15}]{}",
        change._number,
        truncate(&change.subject, 50),
        truncate(&change.branch, 15),
        conflict_text
    );
    Ok(())
}
