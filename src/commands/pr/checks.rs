use crate::client::GerritClient;
use crate::models::{ChangeDetail, SubmitRequirementResultInfo};
use anyhow::{Result, bail};
use std::time::Duration;
use tokio::time::sleep;

pub fn format_checks(reqs: &[SubmitRequirementResultInfo]) -> (String, usize, usize, usize) {
    let mut passing = 0;
    let mut failing = 0;
    let mut pending = 0; // Not perfectly mapped in Gerrit

    for req in reqs {
        match req.status.as_str() {
            "SATISFIED" => passing += 1,
            "UNSATISFIED" => failing += 1,
            "NOT_APPLICABLE" | "OVERRIDDEN" => passing += 1, // Treat overridden/NA as passing
            _ => pending += 1,
        }
    }

    let mut output = String::new();
    if failing > 0 {
        output.push_str("Some checks were not successful\n");
    } else if pending > 0 {
        output.push_str("Some checks are pending\n");
    } else {
        output.push_str("All checks were successful\n");
    }

    output.push_str(&format!(
        "{} failing, {} successful, 0 skipped, {} pending\n\n",
        failing, passing, pending
    ));

    for req in reqs {
        let symbol = match req.status.as_str() {
            "SATISFIED" => "✓",
            "NOT_APPLICABLE" | "OVERRIDDEN" => "-",
            "UNSATISFIED" => "X",
            _ => "?",
        };

        let status_text = match req.status.as_str() {
            "SATISFIED" => "pass",
            "UNSATISFIED" => "fail",
            "NOT_APPLICABLE" | "OVERRIDDEN" => "skip",
            _ => "pending",
        };

        output.push_str(&format!("{}  {:<20} ({})\n", symbol, req.name, status_text));
    }

    (output, passing, failing, pending)
}

pub async fn execute(
    client: &GerritClient,
    change: &str,
    watch: bool,
    fail_fast: bool,
    interval: u32,
    _required: bool,
    web: bool,
) -> Result<()> {
    if web {
        // Note: in a full implementation we would actually open the browser.
        // For now, we delegate web handling to the standard browse workflow or just print it.
        let url = format!("{}/c/{}", client.host(), change);
        println!("Opening {} in your browser.", url);
        if !cfg!(test) {
            let _ = webbrowser::open(&url);
        }
        return Ok(());
    }

    loop {
        let path = format!("/changes/{}/detail?o=SUBMIT_REQUIREMENTS", change);
        let detail: ChangeDetail = client.fetch_json(&path).await?;

        let reqs = detail.submit_requirements.unwrap_or_default();
        let (output, _passing, failing, pending) = format_checks(&reqs);
        print!("{}", output);

        if !watch {
            if failing > 0 {
                bail!("Some checks were not successful");
            } else if pending > 0 {
                bail!("Some checks are pending");
            }
            break;
        }

        if fail_fast && failing > 0 {
            bail!("Some checks were not successful");
        }

        if pending == 0 {
            if failing > 0 {
                bail!("Some checks were not successful");
            }
            break;
        }

        sleep(Duration::from_secs(interval as u64)).await;
        print!("{}[2J{}[1;1H", 27 as char, 27 as char);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_checks_all_pass() {
        let reqs = vec![
            SubmitRequirementResultInfo {
                name: "Code-Review".to_string(),
                status: "SATISFIED".to_string(),
            },
            SubmitRequirementResultInfo {
                name: "Verified".to_string(),
                status: "SATISFIED".to_string(),
            },
        ];
        let (output, passing, failing, pending) = format_checks(&reqs);
        assert_eq!(passing, 2);
        assert_eq!(failing, 0);
        assert_eq!(pending, 0);
        assert!(output.contains("All checks were successful"));
        assert!(output.contains("✓  Code-Review          (pass)"));
        assert!(output.contains("✓  Verified             (pass)"));
    }

    #[test]
    fn test_format_checks_with_failures() {
        let reqs = vec![
            SubmitRequirementResultInfo {
                name: "Code-Review".to_string(),
                status: "UNSATISFIED".to_string(),
            },
            SubmitRequirementResultInfo {
                name: "Verified".to_string(),
                status: "SATISFIED".to_string(),
            },
        ];
        let (output, passing, failing, pending) = format_checks(&reqs);
        assert_eq!(passing, 1);
        assert_eq!(failing, 1);
        assert_eq!(pending, 0);
        assert!(output.contains("Some checks were not successful"));
        assert!(output.contains("1 failing, 1 successful, 0 skipped, 0 pending"));
        assert!(output.contains("X  Code-Review          (fail)"));
        assert!(output.contains("✓  Verified             (pass)"));
    }

    #[test]
    fn test_format_checks_with_pending() {
        let reqs = vec![SubmitRequirementResultInfo {
            name: "Code-Review".to_string(),
            status: "PENDING".to_string(),
        }];
        let (output, passing, failing, pending) = format_checks(&reqs);
        assert_eq!(passing, 0);
        assert_eq!(failing, 0);
        assert_eq!(pending, 1);
        assert!(output.contains("Some checks are pending"));
        assert!(output.contains("0 failing, 0 successful, 0 skipped, 1 pending"));
        assert!(output.contains("?  Code-Review          (pending)"));
    }
}
