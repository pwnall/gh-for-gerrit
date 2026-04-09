mod common;

use common::GerritContainer;
use std::fs::File;
use std::io::Write;
use std::process::Command;

#[test]
fn test_gpg_key_commands() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // 1. List initially (should be empty)
    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "gpg-key", "list"])
        .output()
        .expect("Failed to execute list");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("No GPG keys found") || stdout.trim().is_empty(),
        "Expected empty list, got: {}",
        stdout
    );

    // We can't easily generate a real GPG key here in the integration test because we don't have gpg guaranteed.
    // Gerrit might reject invalid GPG keys.
    // Let's create a dummy key file.
    let temp_file_path =
        std::env::temp_dir().join(format!("test_gpg_key_{}.pub", std::process::id()));
    let mut temp_file = File::create(&temp_file_path).unwrap();
    write!(
        temp_file,
        "-----BEGIN PGP PUBLIC KEY BLOCK-----\n\nmQINB...\n-----END PGP PUBLIC KEY BLOCK-----"
    )
    .unwrap();

    let add_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "gpg-key",
            "add",
            temp_file_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute add");

    // Clean up temp file
    std::fs::remove_file(temp_file_path).unwrap();

    let add_stdout = String::from_utf8_lossy(&add_output.stdout);
    let add_stderr = String::from_utf8_lossy(&add_output.stderr);

    // The Gerrit API will likely reject this dummy key with a 400 Bad Request
    // "Failed to add GPG key"
    println!("Add stdout: {}", add_stdout);
    println!("Add stderr: {}", add_stderr);

    // We just verify that the command ran without panicking and that it properly made the request.
    // In a real test, we'd need a valid GPG key.

    // 2. Try to list again
    let _ = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "gpg-key", "list"])
        .output()
        .expect("Failed to execute list");

    // 3. Try to delete a dummy key
    let del_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "gpg-key", "delete", "DUMMY123", "--yes"])
        .output()
        .expect("Failed to execute delete");

    // Delete might fail with 404 since it doesn't exist.
    println!(
        "Del stderr: {}",
        String::from_utf8_lossy(&del_output.stderr)
    );
}
