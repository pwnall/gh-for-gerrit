mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_pr_view_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // Viewing a non-existent change should fail with a Gerrit API error, not an auth error
    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "pr", "view", "99999"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Gerrit API error: 404"));
}
