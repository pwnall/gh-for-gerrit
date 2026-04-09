mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_pr_diff_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // Viewing a diff for a non-existent change should fail with 404
    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "pr", "diff", "99999"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));

    // Ensure flags are accepted
    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "pr",
            "diff",
            "99999",
            "--patch",
            "--name-only",
            "--exclude",
            "*.txt",
            "--color",
            "always",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));
}
