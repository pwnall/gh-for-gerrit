use crate::client::GerritClient;
use crate::commands::repo::get_current_project_from_git;
use crate::models::{LabelDefinitionInfo, LabelDefinitionInput};
use anyhow::Result;
use std::collections::HashSet;
use urlencoding::encode;

pub async fn execute(
    client: &GerritClient,
    source_repository: &str,
    force: bool,
    repo: &Option<String>,
) -> Result<()> {
    let dest_repo = if let Some(r) = repo {
        r.clone()
    } else {
        get_current_project_from_git()?
    };

    let encoded_source = encode(source_repository).into_owned();
    let encoded_dest = encode(&dest_repo).into_owned();

    let source_labels: Vec<LabelDefinitionInfo> = client
        .fetch_json(&format!("/projects/{}/labels/", encoded_source))
        .await?;

    let dest_labels: Vec<LabelDefinitionInfo> = client
        .fetch_json(&format!("/projects/{}/labels/", encoded_dest))
        .await?;

    let dest_label_names: HashSet<String> =
        dest_labels.into_iter().filter_map(|l| l.name).collect();

    for info in source_labels {
        let name = info.name.clone().unwrap_or_default();
        if !force && dest_label_names.contains(&name) {
            println!("Skipping label '{}' (already exists)", name);
            continue;
        }

        let input = LabelDefinitionInput {
            commit_message: Some(format!("Clone label {}", name)),
            name: None,
            function: info.function,
            values: Some(info.values.clone()),
            default_value: info.default_value,
            branches: info.branches.clone(),
            can_override: info.can_override,
            copy_any_score: info.copy_any_score,
            copy_min_score: info.copy_min_score,
            copy_max_score: info.copy_max_score,
            copy_all_scores_if_no_change: info.copy_all_scores_if_no_change,
            copy_all_scores_if_no_code_change: info.copy_all_scores_if_no_code_change,
            copy_all_scores_on_trivial_rebase: info.copy_all_scores_on_trivial_rebase,
            copy_all_scores_on_merge_first_parent_update: info
                .copy_all_scores_on_merge_first_parent_update,
            copy_values: info.copy_values.clone(),
            allow_post_submit: info.allow_post_submit,
            ignore_self_approval: info.ignore_self_approval,
            description: info.description.clone(),
        };

        client
            .put_json::<LabelDefinitionInfo>(
                &format!("/projects/{}/labels/{}", encoded_dest, encode(&name)),
                serde_json::to_value(input)?,
            )
            .await?;
        println!("Cloned label '{}'", name);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    // Tests for any isolated logic in label clone.
}
