mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_repo_unarchive_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let repo_name = "test-repo-for-unarchive";

    // 1. Create a repository
    let create_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", repo_name])
        .output()
        .expect("Failed to execute gh-for-gerrit create");
    assert!(create_output.status.success(), "Failed to create project");

    // 2. Archive the repository
    let archive_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "archive", repo_name, "--yes"])
        .output()
        .expect("Failed to execute gh-for-gerrit archive");
    assert!(archive_output.status.success(), "Failed to archive project");

    // 3. Unarchive the repository
    let unarchive_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "unarchive", repo_name, "--yes"])
        .output()
        .expect("Failed to execute gh-for-gerrit unarchive");
    assert!(
        unarchive_output.status.success(),
        "Failed to unarchive project"
    );

    let unarchive_stdout = String::from_utf8_lossy(&unarchive_output.stdout);
    assert!(unarchive_stdout.contains("Unarchived repository test-repo-for-unarchive"));

    // 4. View the repository to verify its state is NOT READ_ONLY
    let view_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "view", repo_name])
        .output()
        .expect("Failed to execute gh-for-gerrit view");
    assert!(view_output.status.success());
    let view_stdout = String::from_utf8_lossy(&view_output.stdout);
    assert!(!view_stdout.contains("State: Archived"));
}
