mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_search_commits_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "search", "commits", "status:open"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PROJECT"));
    assert!(stdout.contains("COMMIT"));
    assert!(stdout.contains("AUTHOR"));
    assert!(stdout.contains("DATE"));
    assert!(stdout.contains("SUBJECT"));
}

#[test]
fn test_search_commits_limit() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "search",
            "commits",
            "status:open",
            "--limit",
            "5",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PROJECT"));
}
