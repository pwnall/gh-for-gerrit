mod common;

use common::GerritContainer;
use std::fs::File;
use std::io::Write;
use std::process::Command;

#[test]
fn test_api_get_with_include() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "api", "/changes/", "-i"])
        .output()
        .expect("Failed to execute gh-for-gerrit api");

    assert!(
        output.status.success(),
        "API command failed: {:?}, stdout: {:?}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("HTTP/"));
    assert!(stdout.contains("200 OK"));
}

#[test]
fn test_api_put_with_fields_and_headers() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "api",
            "projects/api-test-project",
            "-X",
            "PUT",
            "-F",
            "description=Created via api test",
            "-F",
            "create_empty_commit=true",
            "-f",
            "submit_type=MERGE_IF_NECESSARY",
            "-H",
            "X-Custom-Header: test-value",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit api");

    assert!(
        output.status.success(),
        "API command failed: {:?}, stdout: {:?}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("api-test-project"));
}

#[test]
fn test_api_post_with_input_file_and_silent() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let temp_file_path =
        std::env::temp_dir().join(format!("test_api_post_{}.json", std::process::id()));
    let mut temp_file = File::create(&temp_file_path).unwrap();
    write!(temp_file, "{{\"description\":\"Another test project\"}}").unwrap();

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "api",
            "projects/api-test-project-2",
            "-X",
            "PUT",
            "--input",
            temp_file_path.to_str().unwrap(),
            "-H",
            "Content-Type: application/json",
            "--silent",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit api");

    std::fs::remove_file(temp_file_path).unwrap();

    assert!(
        output.status.success(),
        "API command failed: {:?}, stdout: {:?}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.trim().is_empty());
}

#[test]
fn test_api_get_with_raw_field_as_query() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "api",
            "changes/",
            "-X",
            "GET",
            "-f",
            "q=status:open",
            "-f",
            "n=1",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit api");

    assert!(
        output.status.success(),
        "API command failed: {:?}, stdout: {:?}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    // It should output a JSON array due to the query param
    assert!(stdout.trim().starts_with("[") || stdout.trim().starts_with("[]"));
}
