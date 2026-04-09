use serde::Deserialize;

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
pub struct RevisionInfo {
    pub _number: u32,
    #[serde(rename = "ref")]
    pub ref_: Option<String>,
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
    pub commit: String,
    pub subject: String,
    pub message: String,
}
