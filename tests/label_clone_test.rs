mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_label_clone_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // Create a source project and a destination project
    let create_src = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-source-repo"])
        .output()
        .expect("Failed to execute create src");
    assert!(
        create_src.status.success(),
        "Failed to create source project"
    );

    let create_dest = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-dest-repo"])
        .output()
        .expect("Failed to execute create dest");
    assert!(
        create_dest.status.success(),
        "Failed to create dest project"
    );

    // The All-Projects repository usually has some default labels like Code-Review.
    // Let's clone labels from All-Projects to test-dest-repo.
    let clone_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "clone",
            "All-Projects",
            "--repo",
            "test-dest-repo",
        ])
        .output()
        .expect("Failed to execute label clone");

    assert!(
        clone_output.status.success(),
        "label clone failed. stdout: {}, stderr: {}",
        String::from_utf8_lossy(&clone_output.stdout),
        String::from_utf8_lossy(&clone_output.stderr)
    );

    let stdout = String::from_utf8_lossy(&clone_output.stdout);
    assert!(stdout.contains("Cloned label 'Code-Review'"));

    // Run it again to test skipping
    let clone_skip_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "clone",
            "All-Projects",
            "--repo",
            "test-dest-repo",
        ])
        .output()
        .expect("Failed to execute label clone again");

    assert!(clone_skip_output.status.success());
    let stdout_skip = String::from_utf8_lossy(&clone_skip_output.stdout);
    assert!(stdout_skip.contains("Skipping label 'Code-Review' (already exists)"));

    // Run it again with --force
    let clone_force_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "clone",
            "All-Projects",
            "--repo",
            "test-dest-repo",
            "--force",
        ])
        .output()
        .expect("Failed to execute label clone with force");

    assert!(clone_force_output.status.success());
    let stdout_force = String::from_utf8_lossy(&clone_force_output.stdout);
    assert!(stdout_force.contains("Cloned label 'Code-Review'"));
}
