mod common;

use std::process::Command;
use common::GerritContainer;

#[test]
fn test_search_prs_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "search", "prs", "status:open"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("NUMBER"));
}
