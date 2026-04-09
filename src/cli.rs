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
}

#[derive(Subcommand)]
pub enum RepoCommands {
    /// Create a new project
    Create {
        /// The name of the project
        name: String,
    },
}

#[derive(Subcommand)]
pub enum AuthCommands {
    /// Check authentication status
    Status,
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
}

#[derive(Subcommand)]
pub enum PrCommands {
    /// List open changes
    List {
        /// Number of changes to list
        #[arg(short = 'n', long, default_value_t = 30)]
        limit: u32,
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
}
