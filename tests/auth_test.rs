mod common;

use common::GerritContainer;
use std::io::Write;
use std::process::Command;

#[test]
fn test_auth_status_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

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

#[test]
fn test_auth_login_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // Generate HTTP password for the admin user, so we have a valid password
    let client = reqwest::blocking::Client::new();
    let res = client
        .put(format!("{}/a/accounts/self/password.http", host))
        .basic_auth("admin", Some("secret"))
        .header("Content-Type", "application/json")
        .body(r#"{"generate": true}"#)
        .send()
        .expect("Failed to call password.http endpoint");
    assert!(res.status().is_success());
    let res_text = res.text().unwrap();
    let json_str = res_text.strip_prefix(")]}'\n").unwrap_or(&res_text);
    let generated_password: String = serde_json::from_str(json_str).unwrap();

    let temp_dir = std::env::temp_dir();
    let cookies_path = temp_dir.join(format!("test_gitcookies_{}", container.container_id));

    let mut child = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &cookies_path)
        .args(&[
            "--host",
            &host,
            "auth",
            "login",
            "--with-token",
            "--hostname",
            &host,
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn gh-for-gerrit auth login");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    let credentials = format!("admin:{}", generated_password);
    stdin
        .write_all(credentials.as_bytes())
        .expect("Failed to write to stdin");

    let output = child.wait_with_output().expect("Failed to read stdout");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "auth login failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("Logged in to"));

    // Verify .gitcookies file
    let cookie_contents =
        std::fs::read_to_string(&cookies_path).expect("Failed to read .gitcookies");
    assert!(cookie_contents.contains(&generated_password));
}
