mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_label_edit_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // 1. Create a repository
    let create_repo = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-label-edit-repo"])
        .output()
        .expect("Failed to execute repo create");
    assert!(create_repo.status.success(), "Failed to create repo");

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
            "Original description",
            "--repo",
            "test-label-edit-repo",
        ])
        .output()
        .expect("Failed to execute label create");
    assert!(
        create_label.status.success(),
        "Failed to create label: {:?}",
        String::from_utf8_lossy(&create_label.stderr)
    );

    // 3. Edit the label (change description)
    let edit_label_desc = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "edit",
            "My-Test-Label",
            "--description",
            "Updated description",
            "--repo",
            "test-label-edit-repo",
        ])
        .output()
        .expect("Failed to execute label edit desc");
    assert!(
        edit_label_desc.status.success(),
        "Failed to edit label description: {:?}",
        String::from_utf8_lossy(&edit_label_desc.stderr)
    );

    let output_str = String::from_utf8_lossy(&edit_label_desc.stdout);
    assert!(output_str.contains("Edited label My-Test-Label in test-label-edit-repo"));

    // 4. Edit the label (rename)
    let edit_label_name = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "edit",
            "My-Test-Label",
            "--name",
            "My-Renamed-Label",
            "--repo",
            "test-label-edit-repo",
        ])
        .output()
        .expect("Failed to execute label edit name");
    assert!(
        edit_label_name.status.success(),
        "Failed to edit label name: {:?}",
        String::from_utf8_lossy(&edit_label_name.stderr)
    );

    let output_str2 = String::from_utf8_lossy(&edit_label_name.stdout);
    assert!(output_str2.contains("Edited label My-Renamed-Label in test-label-edit-repo"));
}
