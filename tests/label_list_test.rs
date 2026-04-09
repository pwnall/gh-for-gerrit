mod common;

use common::GerritContainer;
use std::process::Command;

#[test]
fn test_label_list_integration() {
    let container = GerritContainer::new();
    let host = container.url();
    let binary_path = env!("CARGO_BIN_EXE_gh-for-gerrit");

    // 1. Create a project
    let create_repo = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&["--host", &host, "repo", "create", "test-label-list-repo"])
        .output()
        .expect("Failed to execute create repo");
    assert!(create_repo.status.success(), "Failed to create project");

    // 2. Create some labels
    for (name, desc) in [
        ("Apple", "Fruit"),
        ("Banana", "Yellow Fruit"),
        ("Cherry", "Red Fruit"),
    ] {
        let create_label = Command::new(binary_path)
            .env("GIT_COOKIES_PATH", &container.cookies_path)
            .args(&[
                "--host",
                &host,
                "label",
                "create",
                name,
                "--description",
                desc,
                "-R",
                "test-label-list-repo",
            ])
            .output()
            .expect("Failed to execute label create");
        assert!(create_label.status.success(), "Label create failed");
    }

    // 3. List all labels
    let list_labels = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "list",
            "-R",
            "test-label-list-repo",
        ])
        .output()
        .expect("Failed to execute label list");
    assert!(list_labels.status.success());
    let stdout = String::from_utf8_lossy(&list_labels.stdout);
    assert!(stdout.contains("Apple\tFruit"));
    assert!(stdout.contains("Banana\tYellow Fruit"));
    assert!(stdout.contains("Cherry\tRed Fruit"));

    // 4. List with search
    let list_search = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "list",
            "-S",
            "Yellow",
            "-R",
            "test-label-list-repo",
        ])
        .output()
        .expect("Failed to execute label list search");
    assert!(list_search.status.success());
    let stdout_search = String::from_utf8_lossy(&list_search.stdout);
    assert!(!stdout_search.contains("Apple"));
    assert!(stdout_search.contains("Banana\tYellow Fruit"));

    // 5. List with limit
    let list_limit = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "list",
            "-L",
            "1",
            "-R",
            "test-label-list-repo",
        ])
        .output()
        .expect("Failed to execute label list limit");
    assert!(list_limit.status.success());
    let stdout_limit = String::from_utf8_lossy(&list_limit.stdout);
    assert_eq!(stdout_limit.trim().lines().count(), 1);

    // 6. List with other formatting arguments
    let list_format = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "list",
            "-R",
            "test-label-list-repo",
            "-q",
            ".",
            "--json",
            "name",
            "-t",
            "text",
            "-w",
        ])
        .output()
        .expect("Failed to execute label list format");
    assert!(list_format.status.success());

    // 7. Order testing
    let list_order_desc = Command::new(binary_path)
        .env("GIT_COOKIES_PATH", &container.cookies_path)
        .args(&[
            "--host",
            &host,
            "label",
            "list",
            "--order",
            "desc",
            "-R",
            "test-label-list-repo",
        ])
        .output()
        .expect("Failed to execute label list order desc");
    assert!(list_order_desc.status.success());
    let stdout_desc = String::from_utf8_lossy(&list_order_desc.stdout);
    let lines_desc: Vec<&str> = stdout_desc.trim().lines().collect();

    // We expect Cherry to be before Banana and Apple
    let pos_cherry = lines_desc
        .iter()
        .position(|r| r.contains("Cherry"))
        .unwrap();
    let pos_banana = lines_desc
        .iter()
        .position(|r| r.contains("Banana"))
        .unwrap();
    let pos_apple = lines_desc.iter().position(|r| r.contains("Apple")).unwrap();
    assert!(pos_cherry < pos_banana);
    assert!(pos_banana < pos_apple);
}
