use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

pub struct GerritContainer {
    pub container_id: String,
    pub port: u16,
    pub cookies_path: PathBuf,
}

impl GerritContainer {
    pub fn new() -> Self {
        println!("Starting Gerrit container...");
        let output = Command::new("docker")
            .args(&[
                "run",
                "-d",
                "-p",
                "0:8080", // Random port
                "gerritcodereview/gerrit:latest",
            ])
            .output()
            .expect("Failed to start Gerrit container");

        let container_id = String::from_utf8_lossy(&output.stdout).trim().to_string();

        // Get the assigned port
        let port_output = Command::new("docker")
            .args(&["port", &container_id, "8080/tcp"])
            .output()
            .expect("Failed to get container port");

        let port_str = String::from_utf8_lossy(&port_output.stdout);
        let port = port_str
            .split(':')
            .last()
            .unwrap()
            .trim()
            .parse::<u16>()
            .expect("Failed to parse port");

        let mut container = Self {
            container_id,
            port,
            cookies_path: PathBuf::new(),
        };

        container.wait_for_ready();
        container.setup_credentials();

        container
    }

    pub fn url(&self) -> String {
        format!("http://localhost:{}", self.port)
    }

    fn wait_for_ready(&self) {
        let start = Instant::now();
        let timeout = Duration::from_secs(120);
        let client = reqwest::blocking::Client::new();

        println!("Waiting for Gerrit to be ready at {}...", self.url());
        let mut ready = false;
        while start.elapsed() < timeout {
            if let Ok(res) = client
                .get(format!("{}/config/server/version", self.url()))
                .send()
            {
                if res.status().is_success() {
                    ready = true;
                    break;
                }
            }
            std::thread::sleep(Duration::from_secs(2));
        }
        if !ready {
            panic!("Gerrit failed to start within timeout");
        }
    }

    fn setup_credentials(&mut self) {
        let username = "admin";
        let password = "secret"; // Default admin password in gerritcodereview/gerrit:latest

        let client = reqwest::blocking::Client::new();
        let res = client
            .put(format!("{}/a/accounts/self/password.http", self.url()))
            .basic_auth(username, Some(password))
            .header("Content-Type", "application/json")
            .body(r#"{"generate": true}"#)
            .send()
            .expect("Failed to call password.http endpoint");

        assert!(
            res.status().is_success(),
            "Failed to generate HTTP password"
        );
        let res_text = res.text().unwrap();
        let json_str = res_text.strip_prefix(")]}'\n").unwrap_or(&res_text);
        let generated_password: String =
            serde_json::from_str(json_str).expect("Failed to parse generated password JSON");

        let temp_dir = std::env::temp_dir();
        self.cookies_path = temp_dir.join(format!("gitcookies_{}", self.container_id));
        let host_domain = self.url().trim_start_matches("http://").to_string();

        let cookie_line = format!(
            "{}\tFALSE\t/\tFALSE\t2147483647\to\t{}={}\n",
            host_domain, username, generated_password
        );
        std::fs::write(&self.cookies_path, cookie_line).expect("Failed to write .gitcookies file");
    }
}

impl Drop for GerritContainer {
    fn drop(&mut self) {
        println!("Stopping Gerrit container {}...", self.container_id);
        let _ = Command::new("docker")
            .args(&["rm", "-f", &self.container_id])
            .output();
        if self.cookies_path.exists() {
            let _ = std::fs::remove_file(&self.cookies_path);
        }
    }
}
