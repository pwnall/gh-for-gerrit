use crate::client::GerritClient;
use anyhow::{Context, Result};
use base64::{engine::general_purpose, Engine as _};
use glob::Pattern;

pub async fn execute(
    client: &GerritClient,
    change: &str,
    _color: Option<String>,
    exclude: &Vec<String>,
    name_only: bool,
    patch: bool,
    web: bool,
) -> Result<()> {
    if web {
        let url = format!("{}/c/{}", client.host(), change);
        println!("Opening {} in your browser.", url);
        webbrowser::open(&url)?;
        return Ok(());
    }

    let path = format!("/changes/{}/revisions/current/patch", change);
    let patch_b64 = client.fetch_raw(&path).await?;
    let decoded = general_purpose::STANDARD
        .decode(patch_b64.replace('\n', ""))
        .context("Failed to decode patch base64")?;
    let full_patch = String::from_utf8_lossy(&decoded).into_owned();

    let output = format_diff(&full_patch, exclude, name_only, patch);
    print!("{}", output);

    Ok(())
}

fn format_diff(
    full_patch: &str,
    exclude: &[String],
    name_only: bool,
    patch: bool,
) -> String {
    let exclude_patterns: Vec<Pattern> = exclude
        .iter()
        .filter_map(|p| Pattern::new(p).ok())
        .collect();

    let mut parts = full_patch.split("\ndiff --git ").peekable();
    let header = parts.next().unwrap_or("");
    
    let mut output = String::new();

    if patch && exclude.is_empty() && !name_only {
        output.push_str(full_patch);
        return output;
    }

    if patch && !name_only {
        output.push_str(header);
    }

    for chunk in parts {
        let full_chunk = format!("diff --git {}", chunk);
        
        let first_line = full_chunk.lines().next().unwrap_or("");
        let file_path = if let Some(stripped) = first_line.strip_prefix("diff --git a/") {
            if let Some(space_idx) = stripped.find(" b/") {
                &stripped[..space_idx]
            } else {
                stripped
            }
        } else {
            ""
        };

        if file_path.is_empty() {
            continue;
        }

        let mut excluded = false;
        for pattern in &exclude_patterns {
            if pattern.matches(file_path) {
                excluded = true;
                break;
            }
        }

        if excluded {
            continue;
        }

        if name_only {
            output.push_str(file_path);
            output.push('\n');
        } else {
            output.push('\n');
            output.push_str(&full_chunk);
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_PATCH: &str = "From 123 Mon Sep 17 00:00:00 2001
From: Author <author@example.com>
Subject: Test

---

diff --git a/file1.txt b/file1.txt
index 1..2
--- a/file1.txt
+++ b/file1.txt
@@ -1 +1 @@
-a
+b
diff --git a/src/file2.rs b/src/file2.rs
index 3..4
--- a/src/file2.rs
+++ b/src/file2.rs
@@ -1 +1 @@
-c
+d";

    #[test]
    fn test_format_diff_default() {
        let out = format_diff(SAMPLE_PATCH, &[], false, false);
        assert!(!out.contains("From 123"));
        assert!(out.contains("diff --git a/file1.txt b/file1.txt"));
        assert!(out.contains("diff --git a/src/file2.rs b/src/file2.rs"));
    }

    #[test]
    fn test_format_diff_patch() {
        let out = format_diff(SAMPLE_PATCH, &[], false, true);
        assert!(out.contains("From 123"));
        assert!(out.contains("diff --git a/file1.txt b/file1.txt"));
    }

    #[test]
    fn test_format_diff_name_only() {
        let out = format_diff(SAMPLE_PATCH, &[], true, false);
        assert_eq!(out, "file1.txt\nsrc/file2.rs\n");
    }

    #[test]
    fn test_format_diff_exclude() {
        let out = format_diff(SAMPLE_PATCH, &["*.txt".to_string()], false, false);
        assert!(!out.contains("file1.txt"));
        assert!(out.contains("src/file2.rs"));
    }

    #[test]
    fn test_format_diff_patch_with_exclude() {
        let out = format_diff(SAMPLE_PATCH, &["*.txt".to_string()], false, true);
        assert!(out.contains("From 123"));
        assert!(!out.contains("file1.txt"));
        assert!(out.contains("src/file2.rs"));
    }
}

