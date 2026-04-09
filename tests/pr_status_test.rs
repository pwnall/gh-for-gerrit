mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_pr_status_empty() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "pr", "status"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Relevant changes"));
    assert!(stdout.contains("Created by you"));
    assert!(stdout.contains("You have no open changes"));
    assert!(stdout.contains("Requesting a code review from you"));
}

#[test]
fn test_pr_status_conflict_status() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "pr", "status", "-c"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Relevant changes"));
    assert!(stdout.contains("Created by you"));
}
