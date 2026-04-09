mod common;

use std::process::Command;
use common::GerritContainer;

#[test]
fn test_browse_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // webbrowser::open might fail in headless environments or depending on the OS setup.
    // We just run it and ensure the output says "Opening..." and it doesn't crash 
    // unconditionally on the URL building.
    
    // Some CI systems have BROWSER=/bin/true to prevent it failing.
    let output = Command::new(binary_path)
        .env("BROWSER", "/bin/true")
        .args(&["--host", &host, "browse", "123"])
        .output()
        .expect("Failed to execute gh-for-gerrit");

    // Depending on the OS, it might still fail (non-zero) if BROWSER isn't perfectly honored.
    // But we can check stdout.
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Opening"));
}
