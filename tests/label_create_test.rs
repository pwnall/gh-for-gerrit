mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_label_create_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // 1. Create a project
    let create_repo = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-label-repo"])
        .output()
        .expect("Failed to execute create repo");
    assert!(create_repo.status.success(), "Failed to create project");

    // 2. Create a label
    let create_label = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "create",
            "My-Test-Label",
            "--description",
            "This is a test label",
            "--color",
            "ff0000",
            "-R",
            "test-label-repo",
        ])
        .output()
        .expect("Failed to execute label create");
    assert!(
        create_label.status.success(),
        "Label create failed: {}",
        String::from_utf8_lossy(&create_label.stderr)
    );

    let stdout = String::from_utf8_lossy(&create_label.stdout);
    assert!(stdout.contains("Created label My-Test-Label in test-label-repo"));

    // 3. Create the same label without force (should fail)
    let create_label_duplicate = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "create",
            "My-Test-Label",
            "--description",
            "This is a test label",
            "-R",
            "test-label-repo",
        ])
        .output()
        .expect("Failed to execute label create duplicate");
    assert!(!create_label_duplicate.status.success());
    let stderr_dup = String::from_utf8_lossy(&create_label_duplicate.stderr);
    assert!(stderr_dup.contains("already exists"));

    // 4. Update the same label with force (should succeed)
    let create_label_force = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "create",
            "My-Test-Label",
            "--description",
            "Updated description",
            "--force",
            "-R",
            "test-label-repo",
        ])
        .output()
        .expect("Failed to execute label create force");
    assert!(
        create_label_force.status.success(),
        "Label create force failed"
    );
    let stdout_force = String::from_utf8_lossy(&create_label_force.stdout);
    assert!(stdout_force.contains("Created label My-Test-Label in test-label-repo"));
}
