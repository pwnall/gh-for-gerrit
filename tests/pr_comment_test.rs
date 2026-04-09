mod common;

use common::GerritContainer;
use std::fs::File;
use std::io::Write;
use std::process::Command;

#[test]
fn test_pr_comment_integration_not_found() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "comment",
            "99999",
            "-b",
            "Test comment",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));
}

#[test]
fn test_pr_comment_body_file() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let file_path = std::env::temp_dir().join("test_comment_body.txt");
    let mut file = File::create(&file_path).unwrap();
    write!(file, "This is a comment from a file").unwrap();

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "comment",
            "99999",
            "-F",
            file_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    std::fs::remove_file(file_path).ok();

    // It should still fail with 404, but the fact that it reaches API means the file was read
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));
}

#[test]
fn test_pr_comment_empty_body() {
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .args(&["pr", "comment", "123", "-b", "   "])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Comment body cannot be empty"));
}

#[test]
fn test_pr_comment_no_body() {
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .args(&["pr", "comment", "123"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Comment body must be provided via --body or --body-file"));
}

#[test]
fn test_pr_comment_unimplemented_flags() {
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .args(&["pr", "comment", "123", "--web"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(
        "--web, --editor, --edit-last, and --delete-last are not yet implemented for Gerrit"
    ));
}
