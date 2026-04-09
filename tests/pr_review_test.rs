mod common;

use common::GerritContainer;
use std::fs::File;
use std::io::Write;
use std::process::Command;

#[test]
fn test_pr_review_integration_not_found() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "pr", "review", "99999", "--approve"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));
}

#[test]
fn test_pr_review_args_conflict() {
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // Try to pass both approve and comment
    let output = Command::new(binary_path)
        .args(&["pr", "review", "123", "--approve", "--comment"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot be used with"));
}

#[test]
fn test_pr_review_body_file() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let file_path = std::env::temp_dir().join("test_review_body.txt");
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "This is a review from a file").unwrap();

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "review",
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
