use clap::{Parser, Subcommand};

const DEFAULT_GERRIT_HOST: &str = "https://gerrit-review.googlesource.com";

/// gh-for-gerrit: A gh-like CLI tool for Gerrit
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Gerrit host URL
    #[arg(long, env = "GERRIT_HOST", default_value = DEFAULT_GERRIT_HOST)]
    pub host: String,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Manage SSH keys
    SshKey {
        #[command(subcommand)]
        ssh_key_command: SshKeyCommands,
    },
    /// Manage GPG keys
    GpgKey {
        #[command(subcommand)]
        gpg_key_command: GpgKeyCommands,
    },
    /// Manage pull requests / changes
    Pr {
        #[command(subcommand)]
        pr_command: PrCommands,
    },
    /// Search for changes
    Search {
        #[command(subcommand)]
        search_command: SearchCommands,
    },
    /// Open a change in the web browser
    Browse {
        /// The change ID or number
        change: String,
    },
    /// Manage repositories/projects
    Repo {
        #[command(subcommand)]
        repo_command: RepoCommands,
    },
    /// Authenticate with Gerrit
    Auth {
        #[command(subcommand)]
        auth_command: AuthCommands,
    },
    /// Manage Gerrit review labels
    Label {
        #[command(subcommand)]
        label_command: LabelCommands,
    },
    /// Make authenticated REST API requests directly to the Gerrit instance
    Api {
        /// API endpoint to call
        endpoint: String,

        /// Add a typed parameter
        #[arg(short = 'F', long, value_name = "key=value")]
        field: Vec<String>,

        /// Add a HTTP request header
        #[arg(short = 'H', long, value_name = "key:value")]
        header: Vec<String>,

        /// The Gerrit hostname for the request
        #[arg(long)]
        hostname: Option<String>,

        /// Include HTTP response status line and headers
        #[arg(short = 'i', long)]
        include: bool,

        /// The file to use as body for the HTTP request
        #[arg(long)]
        input: Option<String>,

        /// The HTTP method for the request
        #[arg(short = 'X', long)]
        method: Option<String>,

        /// Add a string parameter
        #[arg(short = 'f', long, value_name = "key=value")]
        raw_field: Vec<String>,

        /// Cache the response, e.g. "3600s", "60m", "1h"
        #[arg(long)]
        cache: Option<String>,

        /// Query to select values from the response using jq syntax
        #[arg(short = 'q', long)]
        jq: Option<String>,

        /// Make additional HTTP requests to fetch all pages of results
        #[arg(long)]
        paginate: bool,

        /// Opt into GitHub API previews (names should omit '-preview')
        #[arg(short = 'p', long)]
        preview: Vec<String>,

        /// Do not print the response body
        #[arg(long)]
        silent: bool,

        /// Use with "--paginate" to return an array of all pages of either JSON arrays or objects
        #[arg(long)]
        slurp: bool,

        /// Format JSON output using a Go template; see "gh help formatting"
        #[arg(short = 't', long)]
        template: Option<String>,

        /// Include full HTTP request and response in the output
        #[arg(long)]
        verbose: bool,
    },
}

#[derive(Subcommand)]
pub enum RepoCommands {
    /// Archive a project
    Archive {
        /// The repository to archive
        repository: Option<String>,

        /// Skip the confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Clone a Gerrit project using git clone
    Clone {
        /// Repository/project to clone
        repository: String,

        /// Directory to clone into
        directory: Option<String>,

        /// Do not add an upstream remote when cloning a fork
        #[arg(long)]
        no_upstream: bool,

        /// Upstream remote name when cloning a fork
        #[arg(short = 'u', long, default_value = "upstream")]
        upstream_remote_name: String,

        /// Additional git clone flags
        #[arg(last = true)]
        gitflags: Vec<String>,
    },
    /// Create a new project
    Create {
        /// The name of the project
        name: String,
    },
    /// Delete a project
    Delete {
        /// The repository to delete
        repository: Option<String>,

        /// Confirm deletion without prompting
        #[arg(long)]
        yes: bool,
    },
    /// Edit repository settings
    Edit {
        /// The repository to edit
        repository: Option<String>,

        /// Description of the repository
        #[arg(short = 'd', long)]
        description: Option<String>,

        /// Set the default branch name for the repository
        #[arg(long)]
        default_branch: Option<String>,
    },
    /// List Gerrit projects
    List {
        /// Maximum number of projects to list
        #[arg(short = 'L', long, default_value_t = 30)]
        limit: u32,

        /// Show only archived repositories
        #[arg(long, conflicts_with = "no_archived")]
        archived: bool,

        /// Show only forks
        #[arg(long)]
        fork: bool,

        /// Filter JSON output using a jq expression
        #[arg(short = 'q', long, name = "expression")]
        jq: Option<String>,

        /// Output JSON with the specified fields
        #[arg(long, name = "fields")]
        json: Option<String>,

        /// Filter by primary coding language
        #[arg(short = 'l', long)]
        language: Option<String>,

        /// Omit archived repositories
        #[arg(long)]
        no_archived: bool,

        /// Show only non-forks
        #[arg(long)]
        source: bool,

        /// Format JSON output using a Go template
        #[arg(short = 't', long, name = "string")]
        template: Option<String>,

        /// Filter by topic
        #[arg(long, value_delimiter = ',')]
        topic: Vec<String>,

        /// Filter by repository visibility: {public|private|internal}
        #[arg(long)]
        visibility: Option<String>,

        /// The owner (prefix in Gerrit) to filter by
        owner: Option<String>,
    },
    /// View project details
    View {
        /// The repository to view
        repository: Option<String>,

        /// View a specific branch of the repository
        #[arg(short = 'b', long)]
        branch: Option<String>,

        /// Filter JSON output using a jq expression
        #[arg(short = 'q', long, name = "expression")]
        jq: Option<String>,

        /// Output JSON with the specified fields
        #[arg(long, name = "fields")]
        json: Option<String>,

        /// Format JSON output using a Go template
        #[arg(short = 't', long, name = "string")]
        template: Option<String>,

        /// Open a repository in the browser
        #[arg(short = 'w', long)]
        web: bool,
    },
    /// Unarchive a project
    Unarchive {
        /// The repository to unarchive
        repository: Option<String>,

        /// Skip the confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
pub enum AuthCommands {
    /// Authenticate with Gerrit (using HTTP passwords)
    #[command(disable_help_flag = true)]
    Login {
        /// The hostname of the Gerrit instance to authenticate with
        #[arg(short = 'h', long)]
        hostname: Option<String>,

        /// The protocol to use for git operations: {ssh|https}
        #[arg(short = 'p', long)]
        git_protocol: Option<String>,

        /// Open a browser to authenticate
        #[arg(short = 'w', long)]
        web: bool,

        /// Read token from standard input
        #[arg(long)]
        with_token: bool,

        /// Copy one-time OAuth device code to clipboard
        #[arg(short = 'c', long)]
        clipboard: bool,

        /// Save authentication credentials in plain text instead of credential store
        #[arg(long)]
        insecure_storage: bool,

        /// Additional authentication scopes to request
        #[arg(short = 's', long)]
        scopes: Vec<String>,

        /// Skip generate/upload SSH key prompt
        #[arg(long)]
        skip_ssh_key: bool,

        /// Print help
        #[arg(long, action = clap::ArgAction::Help)]
        help: Option<bool>,
    },
    /// Check authentication status
    Status,
}

#[derive(Subcommand)]
pub enum LabelCommands {
    /// Clones labels from one repository to another
    Clone {
        /// Source repository to clone labels from
        source_repository: String,

        /// Overwrite labels in the destination repository
        #[arg(short = 'f', long)]
        force: bool,

        /// Select another destination repository using the [HOST/]OWNER/REPO format
        #[arg(short = 'R', long)]
        repo: Option<String>,
    },
    /// Create a new label
    Create {
        /// Name of the label
        name: String,

        /// Color of the label
        #[arg(short = 'c', long)]
        color: Option<String>,

        /// Description of the label
        #[arg(short = 'd', long)]
        description: Option<String>,

        /// Update the label color and description if label already exists
        #[arg(short = 'f', long)]
        force: bool,

        /// Select another repository using the [HOST/]OWNER/REPO format
        #[arg(short = 'R', long)]
        repo: Option<String>,
    },
    /// Edit a label
    Edit {
        /// Name of the label to edit
        name: String,

        /// Color of the label
        #[arg(short = 'c', long)]
        color: Option<String>,

        /// Description of the label
        #[arg(short = 'd', long)]
        description: Option<String>,

        /// New name of the label
        #[arg(short = 'n', long = "name")]
        new_name: Option<String>,

        /// Select another repository using the [HOST/]OWNER/REPO format
        #[arg(short = 'R', long)]
        repo: Option<String>,
    },
    /// List labels in a repository
    List {
        /// Filter JSON output using a jq expression
        #[arg(short = 'q', long)]
        jq: Option<String>,

        /// Output JSON with the specified fields
        #[arg(long)]
        json: Option<String>,

        /// Maximum number of labels to fetch
        #[arg(short = 'L', long, default_value_t = 30)]
        limit: u32,

        /// Order of labels returned: {asc|desc}
        #[arg(long, default_value = "asc")]
        order: String,

        /// Search label names and descriptions
        #[arg(short = 'S', long)]
        search: Option<String>,

        /// Sort fetched labels: {created|name}
        #[arg(long, default_value = "created")]
        sort: String,

        /// Format JSON output using a Go template; see "gh help formatting"
        #[arg(short = 't', long)]
        template: Option<String>,

        /// List labels in the web browser
        #[arg(short = 'w', long)]
        web: bool,

        /// Select another repository using the [HOST/]OWNER/REPO format
        #[arg(short = 'R', long)]
        repo: Option<String>,
    },
    /// Delete a label from a repository
    Delete {
        /// Name of the label
        name: String,

        /// Confirm deletion without prompting
        #[arg(long)]
        yes: bool,

        /// Select another repository using the [HOST/]OWNER/REPO format
        #[arg(short = 'R', long)]
        repo: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum SearchCommands {
    /// Search for changes/prs
    Prs {
        /// The Gerrit query string
        query: String,

        /// Number of changes to list
        #[arg(short = 'n', long, default_value_t = 30)]
        limit: u32,
    },
    /// Search for commits
    Commits {
        /// The Gerrit query string
        #[arg(default_value = "")]
        query: String,

        /// Maximum number of commits to fetch
        #[arg(short = 'L', long, default_value_t = 30)]
        limit: u32,
    },
    /// Search for repositories
    Repos {
        /// The Gerrit query string
        query: String,

        /// Maximum number of repositories to fetch
        #[arg(short = 'L', long, default_value_t = 30)]
        limit: u32,
    },
}

#[derive(Subcommand)]
pub enum PrCommands {
    /// Create a pull request
    Create {
        /// Assign people by their login. Use "@me" to self-assign.
        #[arg(short = 'a', long, value_delimiter = ',')]
        assignee: Vec<String>,

        /// The branch into which you want your code merged
        #[arg(short = 'B', long)]
        base: Option<String>,

        /// Body for the pull request
        #[arg(short = 'b', long)]
        body: Option<String>,

        /// Read body text from file (use "-" to read from standard input)
        #[arg(short = 'F', long, name = "body-file", conflicts_with = "body")]
        body_file: Option<String>,

        /// Mark pull request as a draft
        #[arg(short = 'd', long)]
        draft: bool,

        /// Print details instead of creating the PR. May still push git changes.
        #[arg(long)]
        dry_run: bool,

        /// Skip prompts and open the text editor to write the title and body in
        #[arg(short = 'e', long)]
        editor: bool,

        /// Use commit info for title and body
        #[arg(short = 'f', long)]
        fill: bool,

        /// Use first commit info for title and body
        #[arg(long)]
        fill_first: bool,

        /// Use commits msg+body for description
        #[arg(long)]
        fill_verbose: bool,

        /// The branch that contains commits for your pull request
        #[arg(short = 'H', long)]
        head: Option<String>,

        /// Add labels by name
        #[arg(short = 'l', long, value_delimiter = ',')]
        label: Vec<String>,

        /// Add the pull request to a milestone by name
        #[arg(short = 'm', long)]
        milestone: Option<String>,

        /// Disable maintainer's ability to modify pull request
        #[arg(long)]
        no_maintainer_edit: bool,

        /// Add the pull request to projects by title
        #[arg(short = 'p', long)]
        project: Option<String>,

        /// Recover input from a failed run of create
        #[arg(long)]
        recover: Option<String>,

        /// Request reviews from people or teams by their handle
        #[arg(short = 'r', long, value_delimiter = ',')]
        reviewer: Vec<String>,

        /// Template file to use as starting body text
        #[arg(short = 'T', long)]
        template: Option<String>,

        /// Title for the pull request
        #[arg(short = 't', long)]
        title: Option<String>,

        /// Open the web browser to create a pull request
        #[arg(short = 'w', long)]
        web: bool,

        /// Select another repository using the [HOST/]OWNER/REPO format
        #[arg(short = 'R', long)]
        repo: Option<String>,
    },
    /// List open changes
    List {
        /// Number of changes to list
        #[arg(short = 'n', long, default_value_t = 30)]
        limit: u32,
    },
    /// Show status of relevant open changes
    Status {
        /// Display the merge conflict status of each change
        #[arg(short = 'c', long)]
        conflict_status: bool,
    },

    /// View the status of checks
    Checks {
        /// The change ID or number
        change: String,

        /// Watch checks until they finish
        #[arg(long)]
        watch: bool,

        /// Exit watch mode on first check failure
        #[arg(long)]
        fail_fast: bool,

        /// Refresh interval in seconds in watch mode
        #[arg(short = 'i', long, default_value_t = 10)]
        interval: u32,

        /// Only show checks that are required
        #[arg(long)]
        required: bool,

        /// Open the web browser to show details about checks
        #[arg(short = 'w', long)]
        web: bool,
    },
    /// View a change
    View {
        /// The change ID or number
        change: String,
    },
    /// Check out a change in git
    Checkout {
        /// The change ID or number
        change: String,

        /// Local branch name to use
        #[arg(short = 'b', long)]
        branch: Option<String>,

        /// Checkout PR with a detached HEAD
        #[arg(long)]
        detach: bool,

        /// Reset the existing local branch to the latest state of the pull request
        #[arg(short = 'f', long)]
        force: bool,

        /// Update all submodules after checkout
        #[arg(long)]
        recurse_submodules: bool,
    },
    /// Add a review/vote to a change
    Review {
        /// The change ID or number
        change: String,

        /// Approve pull request
        #[arg(short = 'a', long, conflicts_with_all = ["comment", "request_changes"])]
        approve: bool,

        /// Specify the body of a review
        #[arg(short = 'b', long)]
        body: Option<String>,

        /// Read body text from file (use "-" to read from standard input)
        #[arg(short = 'F', long, name = "body-file", conflicts_with = "body")]
        body_file: Option<String>,

        /// Comment on a pull request
        #[arg(short = 'c', long, conflicts_with_all = ["approve", "request_changes"])]
        comment: bool,

        /// Request changes on a pull request
        #[arg(short = 'r', long, conflicts_with_all = ["approve", "comment"])]
        request_changes: bool,
    },
    /// View changes in a pull request
    Diff {
        /// The change ID or number
        change: String,

        /// Use color in diff output
        #[arg(long)]
        color: Option<String>,

        /// Exclude files matching glob patterns from the diff
        #[arg(short = 'e', long = "exclude")]
        exclude: Vec<String>,

        /// Display only names of changed files
        #[arg(long)]
        name_only: bool,

        /// Display diff in patch format
        #[arg(long)]
        patch: bool,

        /// Open the pull request diff in the browser
        #[arg(short = 'w', long)]
        web: bool,
    },
    /// Add a comment to a change
    Comment {
        /// The change ID or number
        change: String,

        /// The comment body text
        #[arg(short = 'b', long)]
        body: Option<String>,

        /// Read body text from file (use "-" to read from standard input)
        #[arg(short = 'F', long, name = "body-file", conflicts_with = "body")]
        body_file: Option<String>,

        /// Create a new comment if no comments are found. Can be used only with --edit-last
        #[arg(long, requires = "edit_last")]
        create_if_none: bool,

        /// Delete the last comment of the current user
        #[arg(long)]
        delete_last: bool,

        /// Edit the last comment of the current user
        #[arg(long)]
        edit_last: bool,

        /// Skip prompts and open the text editor to write the body in
        #[arg(short = 'e', long)]
        editor: bool,

        /// Open the web browser to write the comment
        #[arg(short = 'w', long)]
        web: bool,

        /// Skip the delete confirmation prompt when --delete-last is provided
        #[arg(long, requires = "delete_last")]
        yes: bool,
    },
    /// Abandon a change
    Close {
        /// The change ID or number
        change: String,

        /// Leave a closing comment
        #[arg(short = 'c', long)]
        comment: Option<String>,

        /// Delete the local and remote branch after close
        #[arg(short = 'd', long)]
        delete_branch: bool,
    },
    /// Restore an abandoned change
    Reopen {
        /// The change ID or number
        change: String,

        /// Leave a reopening comment
        #[arg(short = 'c', long)]
        comment: Option<String>,
    },
    /// Revert a submitted change
    Revert {
        /// The change ID or number
        change: String,

        /// Body for the revert change
        #[arg(short = 'b', long)]
        body: Option<String>,

        /// Read body text from file (use "-" to read from standard input)
        #[arg(short = 'F', long, name = "body-file", conflicts_with = "body")]
        body_file: Option<String>,

        /// Mark revert change as a draft
        #[arg(short = 'd', long)]
        draft: bool,

        /// Title for the revert change
        #[arg(short = 't', long)]
        title: Option<String>,
    },
    /// Edit a change's metadata
    Edit {
        /// The change ID or number
        change: String,

        /// Add assigned users by their login
        #[arg(long, value_delimiter = ',')]
        add_assignee: Vec<String>,

        /// Add labels by name
        #[arg(long, value_delimiter = ',')]
        add_label: Vec<String>,

        /// Add reviewers by their login
        #[arg(long, value_delimiter = ',')]
        add_reviewer: Vec<String>,

        /// Change the base branch for this change
        #[arg(short = 'B', long)]
        base: Option<String>,

        /// Set the new body
        #[arg(short = 'b', long)]
        body: Option<String>,

        /// Read body text from file (use "-" to read from standard input)
        #[arg(short = 'F', long, name = "body-file", conflicts_with = "body")]
        body_file: Option<String>,

        /// Remove assigned users by their login
        #[arg(long, value_delimiter = ',')]
        remove_assignee: Vec<String>,

        /// Remove labels by name
        #[arg(long, value_delimiter = ',')]
        remove_label: Vec<String>,

        /// Remove reviewers by their login
        #[arg(long, value_delimiter = ',')]
        remove_reviewer: Vec<String>,

        /// Set the new title
        #[arg(short = 't', long)]
        title: Option<String>,
    },
    /// Mark a WIP (Work In Progress) change as ready for review
    Ready {
        /// The change ID or number
        change: String,

        /// Convert a change to "draft" (WIP)
        #[arg(long)]
        undo: bool,
    },
    /// Update a pull request branch with latest changes of the base branch
    UpdateBranch {
        /// The change ID or number
        change: String,

        /// Update PR branch by rebasing on top of latest base branch
        #[arg(long)]
        rebase: bool,
    },
    /// Submit a change
    Merge {
        /// The change ID or number
        change: String,

        /// Delete the local and remote branch after merge
        #[arg(short = 'd', long)]
        delete_branch: bool,

        /// Merge the commits with the base branch
        #[arg(short = 'm', long, conflicts_with_all = ["rebase", "squash"])]
        merge: bool,

        /// Rebase the commits onto the base branch
        #[arg(short = 'r', long, conflicts_with_all = ["merge", "squash"])]
        rebase: bool,

        /// Squash the commits into one commit and merge it into the base branch
        #[arg(short = 's', long, conflicts_with_all = ["merge", "rebase"])]
        squash: bool,

        /// Use administrator privileges to merge a pull request that does not meet requirements
        #[arg(long)]
        admin: bool,

        /// Email text for merge commit author
        #[arg(short = 'A', long)]
        author_email: Option<String>,

        /// Automatically merge only after necessary requirements are met
        #[arg(long)]
        auto: bool,

        /// Body text for the merge commit
        #[arg(short = 'b', long)]
        body: Option<String>,

        /// Read body text from file (use "-" to read from standard input)
        #[arg(short = 'F', long, name = "body-file", conflicts_with = "body")]
        body_file: Option<String>,

        /// Disable auto-merge for this pull request
        #[arg(long)]
        disable_auto: bool,

        /// Commit SHA that the pull request head must match to allow merge
        #[arg(long)]
        match_head_commit: Option<String>,

        /// Subject text for the merge commit
        #[arg(short = 't', long)]
        subject: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum GpgKeyCommands {
    /// Add a GPG key to your Gerrit account
    Add {
        /// File containing the GPG public key
        #[arg(value_name = "key-file")]
        key_file: Option<String>,

        /// Title for the new key
        #[arg(short = 't', long)]
        title: Option<String>,
    },
    /// Delete a GPG key from your Gerrit account
    Delete {
        /// Key ID to delete
        #[arg(value_name = "key-id")]
        key_id: String,

        /// Skip the confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Lists GPG keys in your Gerrit account
    List,
}

#[derive(Subcommand)]
pub enum SshKeyCommands {
    /// Add an SSH key to your Gerrit account
    Add {
        /// File containing the SSH public key
        #[arg(value_name = "key-file")]
        key_file: Option<String>,

        /// Title for the new key
        #[arg(short = 't', long)]
        title: Option<String>,

        /// Type of the ssh key: {authentication|signing}
        #[arg(long, default_value = "authentication")]
        type_: String,
    },
    /// Delete an SSH key from your Gerrit account
    Delete {
        /// Key ID to delete
        #[arg(value_name = "key-id")]
        key_id: String,

        /// Skip the confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Lists SSH keys in your Gerrit account
    List,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repo_clone_cli() {
        let cmd = Cli::parse_from(&["gh-for-gerrit", "repo", "clone", "my-repo"]);
        match cmd.command {
            Commands::Repo {
                repo_command:
                    RepoCommands::Clone {
                        repository,
                        directory,
                        no_upstream,
                        upstream_remote_name,
                        gitflags,
                    },
            } => {
                assert_eq!(repository, "my-repo");
                assert_eq!(directory, None);
                assert_eq!(no_upstream, false);
                assert_eq!(upstream_remote_name, "upstream");
                assert!(gitflags.is_empty());
            }
            _ => panic!("Expected RepoCommands::Clone"),
        }

        let cmd = Cli::parse_from(&[
            "gh-for-gerrit",
            "repo",
            "clone",
            "my-repo",
            "my-dir",
            "--no-upstream",
            "-u",
            "origin",
            "--",
            "--depth=1",
        ]);
        match cmd.command {
            Commands::Repo {
                repo_command:
                    RepoCommands::Clone {
                        repository,
                        directory,
                        no_upstream,
                        upstream_remote_name,
                        gitflags,
                    },
            } => {
                assert_eq!(repository, "my-repo");
                assert_eq!(directory, Some("my-dir".to_string()));
                assert_eq!(no_upstream, true);
                assert_eq!(upstream_remote_name, "origin");
                assert_eq!(gitflags, vec!["--depth=1"]);
            }
            _ => panic!("Expected RepoCommands::Clone"),
        }
    }
}
