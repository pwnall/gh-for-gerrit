use crate::client::GerritClient;
use anyhow::{Context, Result};
use std::io::Read;
use std::path::PathBuf;

#[allow(clippy::too_many_arguments)]
pub async fn execute(
    client: &GerritClient,
    hostname: Option<String>,
    _git_protocol: Option<String>,
    _web: bool,
    with_token: bool,
    _clipboard: bool,
    _insecure_storage: bool,
    _scopes: Vec<String>,
    _skip_ssh_key: bool,
) -> Result<()> {
    let mut token = String::new();
    if with_token {
        std::io::stdin().read_to_string(&mut token)?;
        token = token.trim().to_string();
    } else {
        println!(
            "Interactive login is not fully supported in this CLI. Please use --with-token and provide your password on stdin."
        );
        println!("We will use GERRIT_USERNAME environment variable for the username.");
        return Ok(());
    }

    let username = std::env::var("GERRIT_USERNAME").unwrap_or_else(|_| "admin".to_string());

    // We can also allow username:password in the token
    let (user, pass) = if token.contains(':') {
        let parts: Vec<&str> = token.splitn(2, ':').collect();
        (parts[0].to_string(), parts[1].to_string())
    } else {
        (username, token)
    };

    let target_host = hostname.unwrap_or_else(|| client.host().to_string());

    // We create a temporary client just to test these credentials
    let test_client = reqwest::Client::new();
    let url = format!("{}/a/accounts/self", target_host.trim_end_matches('/'));

    let res = test_client
        .get(&url)
        .basic_auth(&user, Some(&pass))
        .send()
        .await?;

    if !res.status().is_success() {
        anyhow::bail!("Authentication failed: HTTP {}", res.status());
    }

    // Write to .gitcookies
    let cookie_file = std::env::var("GIT_COOKIES_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home).join(".gitcookies")
        });

    let target_domain = target_host
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or(&target_host);

    let cookie_line = format!(
        "{}\tFALSE\t/\tFALSE\t2147483647\to\t{}={}\n",
        target_domain, user, pass
    );

    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&cookie_file)
        .context("Failed to open .gitcookies for appending")?;

    file.write_all(cookie_line.as_bytes())?;

    println!("Logged in to {} as {}", target_domain, user);
    Ok(())
}
