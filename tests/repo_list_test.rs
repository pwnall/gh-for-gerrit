mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_repo_list_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // First create a repository to ensure we have something to list
    let create_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-repo-for-list"])
        .output()
        .expect("Failed to execute gh-for-gerrit create");

    assert!(create_output.status.success(), "Failed to create project");

    // Test simple list
    let list_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "list"])
        .output()
        .expect("Failed to execute gh-for-gerrit list");

    assert!(list_output.status.success());
    let stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(
        stdout.contains("test-repo-for-list"),
        "Missing test repo in output"
    );

    // Test with --limit
    let limit_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "list", "--limit", "1"])
        .output()
        .expect("Failed to execute gh-for-gerrit list with limit");

    assert!(limit_output.status.success());
    let stdout_limit = String::from_utf8_lossy(&limit_output.stdout);
    assert!(stdout_limit.lines().count() <= 1);
}

#[test]
fn test_repo_list_archived_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // For archived test, we ideally need an archived repo. We will just test that the
    // flags are accepted and don't panic. The API may return 0 results.
    let list_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "list", "--archived"])
        .output()
        .expect("Failed to execute gh-for-gerrit list --archived");

    assert!(list_output.status.success());

    let list_output2 = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "list", "--no-archived"])
        .output()
        .expect("Failed to execute gh-for-gerrit list --no-archived");

    assert!(list_output2.status.success());
}

#[test]
fn test_repo_list_owner_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let create_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "my-owner/test-repo"])
        .output()
        .expect("Failed to execute gh-for-gerrit create");

    assert!(create_output.status.success(), "Failed to create project");

    // Search by prefix "my-owner/"
    let list_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "list", "my-owner/"])
        .output()
        .expect("Failed to execute gh-for-gerrit list with owner");

    assert!(list_output.status.success());
    let stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(stdout.contains("my-owner/test-repo"));
}
