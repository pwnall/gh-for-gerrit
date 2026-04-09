mod common;

use common::GerritContainer;
use std::fs::File;
use std::io::Write;
use std::process::Command;

#[test]
fn test_pr_edit_integration_not_found() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // Try to edit a non-existent change
    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "edit",
            "99999",
            "--title",
            "New Title",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));
}

#[test]
fn test_pr_edit_body_file() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let file_path = std::env::temp_dir().join("test_edit_body.txt");
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "This is a body from a file").unwrap();

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "edit",
            "99999",
            "-F",
            file_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    std::fs::remove_file(file_path).ok();

    // It should fail with 404 because change doesn't exist, but it implies it read the file
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));
}

#[test]
fn test_pr_edit_args_conflict() {
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // Try to pass both body and body-file
    let output = Command::new(binary_path)
        .args(&[
            "pr",
            "edit",
            "123",
            "--body",
            "Some body",
            "-F",
            "some_file.txt",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot be used with"));
}

#[test]
fn test_pr_edit_labels_and_reviewers() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // Try to edit a non-existent change with reviewers and labels
    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "edit",
            "99999",
            "--add-reviewer",
            "testuser",
            "--add-label",
            "bug",
            "--remove-label",
            "enhancement",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));
}
