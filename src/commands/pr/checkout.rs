use crate::client::GerritClient;
use crate::models::ChangeDetail;
use anyhow::{Context, Result};
use std::process::Command;

pub async fn execute(
    client: &GerritClient,
    change: &str,
    branch_arg: Option<String>,
    detach: bool,
    force: bool,
    recurse_submodules: bool,
) -> Result<()> {
    let path = format!("/changes/{}?o=CURRENT_REVISION", change);
    let detail: ChangeDetail = client.fetch_json(&path).await?;

    let rev_id = detail
        .current_revision
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("No current revision found for change"))?;
    let revisions = detail
        .revisions
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("No revisions found for change"))?;
    let rev_info = revisions
        .get(rev_id)
        .ok_or_else(|| anyhow::anyhow!("Current revision info not found"))?;
    let fetch_ref = rev_info
        .ref_
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("No fetch ref found for current revision"))?;

    // Fetch the ref from origin
    let fetch_status = Command::new("git")
        .arg("fetch")
        .arg("origin")
        .arg(fetch_ref)
        .status()
        .context("Failed to execute git fetch")?;

    if !fetch_status.success() {
        anyhow::bail!("git fetch failed");
    }

    let mut checkout_cmd = Command::new("git");
    checkout_cmd.arg("checkout");

    if detach {
        checkout_cmd.arg("--detach");
        checkout_cmd.arg("FETCH_HEAD");
    } else {
        let branch_name = branch_arg.unwrap_or_else(|| {
            detail
                .topic
                .clone()
                .unwrap_or_else(|| format!("change-{}", detail._number))
        });

        if force {
            checkout_cmd.arg("-B");
        } else {
            checkout_cmd.arg("-b");
        }
        checkout_cmd.arg(&branch_name);
        checkout_cmd.arg("FETCH_HEAD");
    }

    let checkout_status = checkout_cmd
        .status()
        .context("Failed to execute git checkout")?;

    if !checkout_status.success() {
        anyhow::bail!("git checkout failed");
    }

    if recurse_submodules {
        let sub_status = Command::new("git")
            .arg("submodule")
            .arg("update")
            .arg("--init")
            .arg("--recursive")
            .status()
            .context("Failed to update submodules")?;

        if !sub_status.success() {
            anyhow::bail!("git submodule update failed");
        }
    }

    Ok(())
}
