mod common;

use common::GerritContainer;
use std::fs::File;
use std::io::Write;
use std::process::Command;

#[test]
fn test_ssh_key_commands() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "ssh-key", "list"])
        .output()
        .expect("Failed to execute list");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("No SSH keys found") || stdout.trim().is_empty(),
        "Expected empty list, got: {}",
        stdout
    );

    let temp_dir = std::env::temp_dir();
    let unique_id = std::process::id();
    let priv_key_path = temp_dir.join(format!("id_rsa_{}", unique_id));
    let pub_key_path = temp_dir.join(format!("id_rsa_{}.pub", unique_id));

    let status = Command::new("ssh-keygen")
        .args(&[
            "-t",
            "rsa",
            "-b",
            "2048",
            "-f",
            priv_key_path.to_str().unwrap(),
            "-N",
            "",
            "-q",
            "-C",
            "test-comment",
        ])
        .status()
        .expect("Failed to run ssh-keygen");
    assert!(status.success(), "ssh-keygen failed");

    let add_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "ssh-key",
            "add",
            pub_key_path.to_str().unwrap(),
            "--title",
            "test title",
            "--type",
            "authentication",
        ])
        .output()
        .expect("Failed to execute add");

    let add_stdout = String::from_utf8_lossy(&add_output.stdout);
    assert!(
        add_stdout.contains("Added SSH key with seq:"),
        "Add failed: {}\n{}",
        add_stdout,
        String::from_utf8_lossy(&add_output.stderr)
    );

    let list_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "ssh-key", "list"])
        .output()
        .expect("Failed to execute list");

    let list_stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(
        list_stdout.contains("test-comment"),
        "List should contain the key comment, got: {}",
        list_stdout
    );

    let first_line = list_stdout.lines().next().unwrap();
    let seq_id = first_line.split('\t').next().unwrap();

    let del_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "ssh-key", "delete", seq_id, "--yes"])
        .output()
        .expect("Failed to execute delete");

    let del_stdout = String::from_utf8_lossy(&del_output.stdout);
    assert!(
        del_stdout.contains(&format!("SSH key '{}' deleted", seq_id)),
        "Delete failed: {}\n{}",
        del_stdout,
        String::from_utf8_lossy(&del_output.stderr)
    );

    let list_output2 = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "ssh-key", "list"])
        .output()
        .expect("Failed to execute list");

    let list_stdout2 = String::from_utf8_lossy(&list_output2.stdout);
    assert!(
        list_stdout2.contains("No SSH keys found") || list_stdout2.trim().is_empty(),
        "Expected empty list after deletion, got: {}",
        list_stdout2
    );

    let _ = std::fs::remove_file(priv_key_path);
    let _ = std::fs::remove_file(pub_key_path);
}
