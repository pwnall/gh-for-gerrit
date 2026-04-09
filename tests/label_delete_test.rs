mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_label_delete_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // 1. Create a project
    let create_repo = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-label-delete-repo"])
        .output()
        .expect("Failed to execute create repo");
    assert!(create_repo.status.success(), "Failed to create project");

    // 2. Create a label to delete
    let create_label = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "create",
            "My-Delete-Label",
            "-R",
            "test-label-delete-repo",
        ])
        .output()
        .expect("Failed to execute label create");
    assert!(create_label.status.success(), "Label create failed");

    // 3. Delete the label with --yes
    let delete_label = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "delete",
            "My-Delete-Label",
            "--yes",
            "-R",
            "test-label-delete-repo",
        ])
        .output()
        .expect("Failed to execute label delete");

    let stderr = String::from_utf8_lossy(&delete_label.stderr);
    assert!(
        delete_label.status.success(),
        "Label delete failed: {}",
        stderr
    );

    let stdout = String::from_utf8_lossy(&delete_label.stdout);
    assert!(stdout.contains("Deleted label My-Delete-Label from test-label-delete-repo"));

    // 4. Verify it's deleted by trying to delete it again (should fail)
    let delete_label_again = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "delete",
            "My-Delete-Label",
            "--yes",
            "-R",
            "test-label-delete-repo",
        ])
        .output()
        .expect("Failed to execute label delete again");

    assert!(
        !delete_label_again.status.success(),
        "Deleting non-existent label should fail"
    );
}
