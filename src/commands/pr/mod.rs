pub mod checkout;
pub mod checks;
pub mod close;
pub mod comment;
pub mod create;
pub mod diff;
pub mod edit;
pub mod list;
pub mod merge;
pub mod ready;
pub mod reopen;
pub mod revert;
pub mod review;
pub mod status;
pub mod update_branch;
pub mod view;

use crate::cli::PrCommands;
use crate::client::GerritClient;
use anyhow::Result;

pub async fn execute(client: &GerritClient, cmd: &PrCommands) -> Result<()> {
    match cmd {
        PrCommands::Create {
            assignee,
            base,
            body,
            body_file,
            draft,
            dry_run,
            editor,
            fill,
            fill_first,
            fill_verbose,
            head,
            label,
            milestone,
            no_maintainer_edit,
            project,
            recover,
            reviewer,
            template,
            title,
            web,
            repo,
        } => {
            create::execute(
                client,
                assignee,
                base,
                body,
                body_file,
                *draft,
                *dry_run,
                *editor,
                *fill,
                *fill_first,
                *fill_verbose,
                head,
                label,
                milestone,
                *no_maintainer_edit,
                project,
                recover,
                reviewer,
                template,
                title,
                *web,
                repo,
            )
            .await
        }
        PrCommands::Status { conflict_status } => status::execute(client, *conflict_status).await,
        PrCommands::List { limit } => list::execute(client, *limit).await,
        PrCommands::Checks {
            change,
            watch,
            fail_fast,
            interval,
            required,
            web,
        } => {
            checks::execute(
                client, change, *watch, *fail_fast, *interval, *required, *web,
            )
            .await
        }
        PrCommands::View { change } => view::execute(client, change).await,
        PrCommands::Ready { change, undo } => ready::execute(client, change, *undo).await,
        PrCommands::UpdateBranch { change, rebase } => {
            update_branch::execute(client, change, *rebase).await
        }
        PrCommands::Close {
            change,
            comment,
            delete_branch,
        } => close::execute(client, change, comment.clone(), *delete_branch).await,
        PrCommands::Reopen { change, comment } => {
            reopen::execute(client, change, comment.clone()).await
        }
        PrCommands::Revert {
            change,
            body,
            body_file,
            draft,
            title,
        } => {
            revert::execute(
                client,
                change,
                body.clone(),
                body_file.clone(),
                *draft,
                title.clone(),
            )
            .await
        }
        PrCommands::Comment {
            change,
            body,
            body_file,
            create_if_none,
            delete_last,
            edit_last,
            editor,
            web,
            yes,
        } => {
            comment::execute(
                client,
                change,
                body.clone(),
                body_file.clone(),
                *create_if_none,
                *delete_last,
                *edit_last,
                *editor,
                *web,
                *yes,
            )
            .await
        }
        PrCommands::Merge {
            change,
            delete_branch,
            merge,
            rebase,
            squash,
            admin,
            author_email,
            auto,
            body,
            body_file,
            disable_auto,
            match_head_commit,
            subject,
        } => {
            merge::execute(
                client,
                change,
                *delete_branch,
                *merge,
                *rebase,
                *squash,
                *admin,
                author_email.clone(),
                *auto,
                body.clone(),
                body_file.clone(),
                *disable_auto,
                match_head_commit.clone(),
                subject.clone(),
            )
            .await
        }
        PrCommands::Diff {
            change,
            color,
            exclude,
            name_only,
            patch,
            web,
        } => {
            diff::execute(
                client,
                change,
                color.clone(),
                exclude,
                *name_only,
                *patch,
                *web,
            )
            .await
        }
        PrCommands::Checkout {
            change,
            branch,
            detach,
            force,
            recurse_submodules,
        } => {
            checkout::execute(
                client,
                change,
                branch.clone(),
                *detach,
                *force,
                *recurse_submodules,
            )
            .await
        }
        PrCommands::Review {
            change,
            approve,
            body,
            body_file,
            comment,
            request_changes,
        } => {
            review::execute(
                client,
                change,
                *approve,
                body.clone(),
                body_file.clone(),
                *comment,
                *request_changes,
            )
            .await
        }
        PrCommands::Edit {
            change,
            add_assignee,
            add_label,
            add_reviewer,
            base,
            body,
            body_file,
            remove_assignee,
            remove_label,
            remove_reviewer,
            title,
        } => {
            edit::execute(
                client,
                change,
                add_assignee,
                add_label,
                add_reviewer,
                base,
                body,
                body_file,
                remove_assignee,
                remove_label,
                remove_reviewer,
                title,
            )
            .await
        }
    }
}
