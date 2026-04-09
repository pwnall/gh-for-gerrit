mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_repo_delete_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // First create a repository to delete
    let create_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-delete-repo"])
        .output()
        .expect("Failed to execute gh-for-gerrit create");

    assert!(create_output.status.success(), "Failed to create project");

    // Test delete with --yes
    let delete_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "repo",
            "delete",
            "test-delete-repo",
            "--yes",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit delete");

    let stderr = String::from_utf8_lossy(&delete_output.stderr);
    assert!(
        delete_output.status.success(),
        "Failed to delete project: {}",
        stderr
    );
    let stdout = String::from_utf8_lossy(&delete_output.stdout);
    assert!(stdout.contains("Deleted repository test-delete-repo"));
}
