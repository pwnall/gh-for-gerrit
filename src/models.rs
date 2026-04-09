use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct ChangeInfo {
    pub _number: u32,
    pub id: String,
    pub project: String,
    pub branch: String,
    pub subject: String,
    pub status: String,
    pub mergeable: Option<bool>,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct ChangeDetail {
    pub _number: u32,
    pub id: String,
    pub project: String,
    pub branch: String,
    pub subject: String,
    pub status: String,
    pub mergeable: Option<bool>,
    pub topic: Option<String>,
    pub current_revision: Option<String>,
    pub revisions: Option<std::collections::HashMap<String, RevisionInfo>>,
    pub submit_requirements: Option<Vec<SubmitRequirementResultInfo>>,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct SubmitRequirementResultInfo {
    pub name: String,
    pub status: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct GitPersonInfo {
    pub name: String,
    pub email: String,
    pub date: String,
    pub tz: i32,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct RevisionInfo {
    pub _number: u32,
    #[serde(rename = "ref")]
    pub ref_: Option<String>,
    pub commit: Option<CommitInfo>,
}

pub fn truncate(s: &str, max_chars: usize) -> String {
    match s.char_indices().nth(max_chars) {
        None => s.to_string(),
        Some((idx, _)) => format!("{}…", &s[..idx]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_truncate() {
        assert_eq!(truncate("hello world", 5), "hello…");
        assert_eq!(truncate("hello", 5), "hello");
        assert_eq!(truncate("short", 10), "short");
        assert_eq!(truncate("a slightly longer string", 10), "a slightly…");
    }
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct ProjectInfo {
    pub id: String,
    pub name: Option<String>,
    pub parent: Option<String>,
    pub description: Option<String>,
    pub state: Option<String>,
    pub branches: Option<std::collections::HashMap<String, String>>,
    pub web_links: Option<Vec<WebLinkInfo>>,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct WebLinkInfo {
    pub name: String,
    pub url: String,
    pub image_url: Option<String>,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct CommitInfo {
    pub commit: Option<String>,
    pub subject: String,
    pub message: String,
    pub author: Option<GitPersonInfo>,
    pub committer: Option<GitPersonInfo>,
}

#[derive(Serialize, Deserialize, Debug)]
#[allow(dead_code)]
pub struct LabelDefinitionInfo {
    pub name: Option<String>,
    pub project: Option<String>,
    pub function: Option<String>,
    pub values: std::collections::BTreeMap<String, String>,
    pub default_value: Option<i16>,
    pub branches: Option<Vec<String>>,
    pub can_override: Option<bool>,
    pub copy_any_score: Option<bool>,
    pub copy_min_score: Option<bool>,
    pub copy_max_score: Option<bool>,
    pub copy_all_scores_if_no_change: Option<bool>,
    pub copy_all_scores_if_no_code_change: Option<bool>,
    pub copy_all_scores_on_trivial_rebase: Option<bool>,
    pub copy_all_scores_on_merge_first_parent_update: Option<bool>,
    pub copy_values: Option<Vec<i16>>,
    pub allow_post_submit: Option<bool>,
    pub ignore_self_approval: Option<bool>,
    pub description: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct LabelDefinitionInput {
    pub commit_message: Option<String>,
    pub name: Option<String>,
    pub function: Option<String>,
    pub values: Option<std::collections::BTreeMap<String, String>>,
    pub default_value: Option<i16>,
    pub branches: Option<Vec<String>>,
    pub can_override: Option<bool>,
    pub copy_any_score: Option<bool>,
    pub copy_min_score: Option<bool>,
    pub copy_max_score: Option<bool>,
    pub copy_all_scores_if_no_change: Option<bool>,
    pub copy_all_scores_if_no_code_change: Option<bool>,
    pub copy_all_scores_on_trivial_rebase: Option<bool>,
    pub copy_all_scores_on_merge_first_parent_update: Option<bool>,
    pub copy_values: Option<Vec<i16>>,
    pub allow_post_submit: Option<bool>,
    pub ignore_self_approval: Option<bool>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ChangeInput {
    pub project: String,
    pub branch: String,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_in_progress: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_change: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_commit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_branch: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merge: Option<MergeInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<AccountInput>,
}

#[derive(Debug, Serialize)]
pub struct MergeInput {
    pub source: String,
}

#[derive(Debug, Serialize)]
pub struct AccountInput {
    pub name: Option<String>,
    pub email: Option<String>,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct GpgKeyInfo {
    pub id: Option<String>,
    pub fingerprint: Option<String>,
    pub user_ids: Option<Vec<String>>,
    pub key: Option<String>,
    pub status: Option<String>,
    pub problems: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SshKeyInfo {
    pub seq: i32,
    pub ssh_public_key: String,
    pub encoded_key: String,
    pub algorithm: String,
    pub comment: Option<String>,
    pub valid: bool,
}
