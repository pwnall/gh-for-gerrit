mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_search_repos_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "search", "repos", "All-Projects"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("All-Projects"));
}

#[test]
fn test_search_repos_with_limit_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "search", "repos", "All", "-L", "1"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Even if there are All-Projects and All-Users, with limit 1, we should only see 1 result,
    // but the output format prints each on a line.
    let line_count = stdout.lines().count();
    assert_eq!(line_count, 1);
}
