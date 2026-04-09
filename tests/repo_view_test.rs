mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_repo_view_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // First create a repository to ensure we have something to view
    let create_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-repo-for-view"])
        .output()
        .expect("Failed to execute gh-for-gerrit create");

    assert!(create_output.status.success(), "Failed to create project");

    // Test simple view
    let view_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "view", "test-repo-for-view"])
        .output()
        .expect("Failed to execute gh-for-gerrit view");

    assert!(view_output.status.success());
    let stdout = String::from_utf8_lossy(&view_output.stdout);
    assert!(
        stdout.contains("test-repo-for-view"),
        "Missing test repo in output"
    );

    // Test with branch flag
    let view_branch_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "repo",
            "view",
            "test-repo-for-view",
            "--branch",
            "main",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit view --branch");

    assert!(view_branch_output.status.success());
    let stdout_branch = String::from_utf8_lossy(&view_branch_output.stdout);
    assert!(stdout_branch.contains("Branch: main"));
}

#[test]
fn test_repo_view_missing_repo() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // If not in a git repo, and no repository provided, it should fail
    // We run the command in a temp dir that is not a git repo to test this.
    let temp_dir = std::env::temp_dir();

    let view_output = Command::new(binary_path)
        .current_dir(temp_dir)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "view"])
        .output()
        .expect("Failed to execute gh-for-gerrit view");

    assert!(!view_output.status.success());
    let stderr = String::from_utf8_lossy(&view_output.stderr);
    assert!(
        stderr.contains("No repository provided and could not infer from current git repository")
    );
}
