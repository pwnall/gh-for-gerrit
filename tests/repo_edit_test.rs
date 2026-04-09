mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_repo_edit_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // First create a repository to ensure we have something to edit
    let create_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-repo-for-edit"])
        .output()
        .expect("Failed to execute gh-for-gerrit create");

    assert!(create_output.status.success(), "Failed to create project");

    // Test editing description and default branch
    let edit_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "repo",
            "edit",
            "test-repo-for-edit",
            "--description",
            "A test repository",
            "--default-branch",
            "refs/heads/master",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit edit");

    if !edit_output.status.success() {
        println!("edit failed:");
        println!("stdout: {}", String::from_utf8_lossy(&edit_output.stdout));
        println!("stderr: {}", String::from_utf8_lossy(&edit_output.stderr));
    }
    assert!(edit_output.status.success());
    let stdout = String::from_utf8_lossy(&edit_output.stdout);
    assert!(
        stdout.contains("Updated description for project test-repo-for-edit"),
        "Missing description update output"
    );
    assert!(
        stdout.contains("Updated default branch for project test-repo-for-edit"),
        "Missing default branch update output"
    );

    // Verify the changes
    let view_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "view", "test-repo-for-edit"])
        .output()
        .expect("Failed to execute gh-for-gerrit view");

    assert!(view_output.status.success());
    let stdout_view = String::from_utf8_lossy(&view_output.stdout);
    assert!(
        stdout_view.contains("A test repository"),
        "Description was not updated"
    );
}

#[test]
fn test_repo_edit_no_changes() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let create_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-repo-edit-none"])
        .output()
        .expect("Failed to execute gh-for-gerrit create");

    assert!(create_output.status.success());

    let edit_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "edit", "test-repo-edit-none"])
        .output()
        .expect("Failed to execute gh-for-gerrit edit");

    assert!(edit_output.status.success());
    let stdout = String::from_utf8_lossy(&edit_output.stdout);
    assert!(stdout.contains("No changes requested."));
}
