mod common;

use common::GerritContainer;
use std::env;
use std::process::Command;

#[test]
fn test_repo_clone_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    let create_output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-clone-repo"])
        .output()
        .expect("Failed to execute gh-for-gerrit repo create");
    assert!(create_output.status.success());

    let temp_dir = env::temp_dir().join(format!("test_repo_clone_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let output = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .current_dir(&temp_dir)
        .args(&[
            "--host",
            &host,
            "repo",
            "clone",
            "test-clone-repo",
            "my-cloned-dir",
            "--no-upstream",
            "-u",
            "upstream",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit repo clone");

    assert!(output.status.success());

    let cloned_repo_path = temp_dir.join("my-cloned-dir");
    assert!(cloned_repo_path.exists());
    assert!(cloned_repo_path.join(".git").exists());

    let output2 = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .current_dir(&temp_dir)
        .args(&[
            "--host",
            &host,
            "repo",
            "clone",
            "test-clone-repo",
            "my-cloned-dir-2",
            "--",
            "--depth=1",
        ])
        .output()
        .expect("Failed to execute gh-for-gerrit repo clone with git flags");

    assert!(output2.status.success());
    let cloned_repo_path2 = temp_dir.join("my-cloned-dir-2");
    assert!(cloned_repo_path2.exists());
    assert!(cloned_repo_path2.join(".git").exists());
}
