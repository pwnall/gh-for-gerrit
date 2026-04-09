mod common;

use common::GerritContainer;
use std::fs::File;
use std::io::Write;
use std::process::Command;

#[test]
fn test_pr_create_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // First try dry run to ensure argument parsing and compat works
    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "create",
            "--title",
            "My New Pull Request",
            "--body",
            "This is the body",
            "--draft",
            "--base",
            "master",
            "--head",
            "feature-branch",
            "--dry-run",
            "--repo",
            "test-project",
            "--assignee",
            "user1",
            "--reviewer",
            "user2",
            "--label",
            "bug",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(
        output.status.success(),
        "Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Dry run: would create change for project"));
    assert!(stdout.contains("Note: Some gh-specific flags are accepted"));
}

#[test]
fn test_pr_create_body_file() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let file_path = std::env::temp_dir().join("test_create_body.txt");
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "This is a body from a file").unwrap();

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "create",
            "--title",
            "My File Pull Request",
            "-F",
            file_path.to_str().unwrap(),
            "--base",
            "master",
            "--repo",
            "test-project",
            "--dry-run",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    std::fs::remove_file(file_path).ok();

    assert!(
        output.status.success(),
        "Stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Dry run: would create change for project 'test-project'"));
}

#[test]
fn test_pr_create_args_conflict() {
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .args(&[
            "pr",
            "create",
            "--title",
            "conflict test",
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
fn test_pr_create_live() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // We can't really create a live change without a branch in a repository,
    // but All-Projects has a refs/meta/config branch we could theoretically target,
    // or we could just target 'master' on 'All-Projects'.
    // It will probably fail with 'branch master not found', but let's test the endpoint hit.

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "create",
            "--title",
            "Live creation test",
            "--base",
            "master",
            "--repo",
            "All-Projects",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    // Output should contain branch not found or success depending on gerrit defaults
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // We just want to make sure it doesn't crash before hitting the API
    assert!(stdout.contains("/c/All-Projects/+/") || stderr.contains("Gerrit API error"));
}
