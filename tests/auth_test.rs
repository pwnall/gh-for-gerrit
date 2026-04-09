mod common;

use std::process::Command;
use common::GerritContainer;

#[test]
fn test_auth_status_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // We can't easily test `auth status` accurately with .gitcookies alone because 
    // `auth status` currently only checks GERRIT_USERNAME and GERRIT_PASSWORD env vars 
    // according to our implementation in `src/commands/auth/mod.rs`.
    // Let's set those env vars directly to test it.

    let output = Command::new(binary_path)
        .env("GERRIT_USERNAME", "admin")
        .env("GERRIT_PASSWORD", "secret")
        .args(&["--host", &host, "auth", "status"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Logged in as admin"));
}
