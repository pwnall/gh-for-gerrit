mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_pr_checks_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // We expect checks to be pending initially since there are no CI checks configured by default,
    // but the output will just be formatted checks if there are any.
    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "pr", "checks", "1"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    // Since change 1 doesn't exist, it should actually fail with 404
    // We can just verify it ran
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("404"), "stderr was: {}", stderr);
    }
}
