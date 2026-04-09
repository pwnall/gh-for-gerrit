# CLI Design

This document tracks the mapping of GitHub CLI (`gh`) commands to Gerrit workflows within `gh-for-gerrit`.

## Implemented `gh` commands

*   `pr`
    *   `pr list`
        *   `-L, --limit <int>`: Maximum number of items to fetch.
    *   `pr view`
        *   `<change>`: View change details by number.
    *   `pr edit`: Edit a change's metadata.
        *   `<change>`: Edit change by number.
        *   `--add-assignee <login>`: Add assigned users by their login.
        *   `--add-label <name>`: Add labels (hashtags) by name.
        *   `--add-reviewer <login>`: Add reviewers to the change.
        *   `-B, --base <branch>`: Change the base branch for the change.
        *   `-b, --body <string>`: Update the commit message body.
        *   `-F, --body-file <file>`: Read body text from file.
        *   `--remove-assignee <login>`: Remove assigned users by their login.
        *   `--remove-label <name>`: Remove labels (hashtags) by name.
        *   `--remove-reviewer <login>`: Remove reviewers from the change.
        *   `-t, --title <string>`: Update the commit message subject.
    *   `pr diff`: View changes in a pull request.
        *   `<change>`: View diff for change by number or ID.
        *   `--color <string>`: Use color in diff output.
        *   `-e, --exclude <patterns>`: Exclude files matching glob patterns.
        *   `--name-only`: Display only names of changed files.
        *   `--patch`: Display diff in patch format.
        *   `-w, --web`: Open the change diff in the web browser.
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `pr checkout`
        *   `<change>`: Check out a change in git (via `refs/changes/xx/yyyyy/zz`).
        *   `-b, --branch <string>`: Local branch name to use.
        *   `--detach`: Checkout change with a detached HEAD.
        *   `-f, --force`: Reset the existing local branch.
        *   `--recurse-submodules`: Update all submodules after checkout
    *   `pr review`: Add a review/vote to a change.
        *   `-a, --approve`: Map to `Code-Review+2`.
        *   `-b, --body <string>`: Specify the body of a review.
        *   `-F, --body-file <file>`: Read body text from file.
        *   `-c, --comment`: Add a message without voting (or `Code-Review+0`).
        *   `-r, --request-changes`: Map to `Code-Review-1` or `Code-Review-2`.
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `pr comment`: Add a comment to a change.
        *   `-b, --body <text>`: The comment body text.
        *   `-w, --web`: Open the web browser to write the comment.
        *   `-F, --body-file file`: Read body text from file (use "-" to read from standard input)
        *   `--create-if-none`: Create a new comment if no comments are found. Can be used only with --edit-last
        *   `--delete-last`: Delete the last comment of the current user
        *   `--edit-last`: Edit the last comment of the current user
        *   `-e, --editor`: Skip prompts and open the text editor to write the body in
        *   `--yes`: Skip the delete confirmation prompt when --delete-last is provided
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `--help`: Show help for command
    *   `pr status`: Show status of relevant open changes.
        *   `-c, --conflict-status`: Display the merge conflict status of each change.
        *   `-q, --jq expression`: Filter JSON output using a jq expression
        *   `--json fields`: Output JSON with the specified fields
        *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `pr ready`: Mark a WIP (Work In Progress) change as ready for review.
        *   `<change>`: Mark change as ready by number or ID.
        *   `--undo`: Convert a change to WIP (draft).
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `pr merge`: Submit a change via the Gerrit REST API.
        *   `<change>`: Merge a pull request on GitHub (for Gerrit, a change).
        *   `-d, --delete-branch`: Delete the local and remote branch after merge.
        *   `-m, --merge`: Merge the commits with the base branch (Submit in Gerrit).
        *   `-r, --rebase`: Rebase the commits onto the base branch before submitting.
        *   `-s, --squash`: Squash the commits into one commit and merge it into the base branch.
        *   `--admin`: Use administrator privileges to merge a pull request that does not meet requirements
        *   `-A, --author-email text`: Email text for merge commit author
        *   `--auto`: Automatically merge only after necessary requirements are met
        *   `-b, --body text`: Body text for the merge commit
        *   `-F, --body-file file`: Read body text from file (use "-" to read from standard input)
        *   `--disable-auto`: Disable auto-merge for this pull request
        *   `--match-head-commit SHA`: Commit SHA that the pull request head must match to allow merge
        *   `-t, --subject text`: Subject text for the merge commit
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `pr close`: Abandon a change.
        *   `-c, --comment <string>`: Leave an abandon comment.
        *   `-d, --delete-branch`: Delete the local and remote branch after close
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `pr reopen`: Restore an abandoned change.
        *   `<change>`: Restore a change by number or ID.
        *   `-c, --comment <string>`: Leave a restore comment.
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `pr update-branch`: Rebase a change on top of the latest base branch.
        *   `<change>`: Update branch for change by number or ID.
        *   `--rebase`: Update PR branch by rebasing on top of latest base branch.
    *   `pr revert`: Revert a submitted change.
        *   `<change>`: Revert a change by number or ID.
        *   `-b, --body <string>`: Body for the revert change.
        *   `-t, --title <string>`: Title for the revert change.
        *   `-F, --body-file file`: Read body text from file (use "-" to read from standard input)
        *   `-d, --draft`: Mark revert pull request as a draft
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
*   `search`
    *   `search prs`
        *   `<query>`: Search using Gerrit's query syntax.
        *   `-L, --limit <int>`: Maximum number of items to fetch.
    *   `--help`: Show help for command
*   `repo`
    *   `repo create`
        *   `<name>`: Create a new project.
    *   `repo list`: List Gerrit projects.
        *   `-L, --limit <int>`: Maximum number of projects to list.
        *   `--archived`: Show only archived repositories
        *   `--fork`: Show only forks
        *   `-q, --jq expression`: Filter JSON output using a jq expression
        *   `--json fields`: Output JSON with the specified fields
        *   `-l, --language string`: Filter by primary coding language
        *   `--no-archived`: Omit archived repositories
        *   `--source`: Show only non-forks
        *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
        *   `--topic strings`: Filter by topic
        *   `--visibility string`: Filter by repository visibility: {public|private|internal}
        *   `--help`: Show help for command
    *   `repo view`: View project details.
        *   `[<repository>]`: The repository to view.
        *   `-b, --branch <string>`: View a specific branch.
        *   `-w, --web`: Open a project in the browser.
        *   `-q, --jq expression`: Filter JSON output using a jq expression
        *   `--json fields`: Output JSON with the specified fields
        *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
        *   `--help`: Show help for command
    *   `--help`: Show help for command
*   `browse`
    *   `browse <change>`: Open a change in the web browser.
    *   `-a, --actions`: Open repository actions
    *   `--blame`: Open blame view for a file
    *   `-b, --branch string`: Select another branch by passing in the branch name
    *   `-c, --commit string[="last"]`: Select another commit by passing in the commit SHA, default is the last commit
    *   `-n, --no-browser`: Print destination URL instead of opening the browser
    *   `-p, --projects`: Open repository projects
    *   `-r, --releases`: Open repository releases
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `-s, --settings`: Open repository settings
    *   `-w, --wiki`: Open repository wiki
    *   `--help`: Show help for command
*   `auth`
    *   `auth status`: Check authentication status.
    *   `--help`: Show help for command

## Applicable `gh` commands (Not yet implemented)

These commands map well to Gerrit concepts (either via the Gerrit REST API or Git support) and are planned for future implementation.

### Pull Requests (`pr`)
Gerrit treats "Changes" identically to Pull Requests.
*   `pr list`: List changes.
    *   `-a, --assignee <string>`: Map to `assignee:` query.
    *   `-A, --author <string>`: Map to `owner:` query.
    *   `-B, --base <string>`: Map to `branch:` query.
    *   `-d, --draft`: Filter by WIP state.
    *   `-H, --head <string>`: Map to topic or source branch query.
    *   `-l, --label <strings>`: Map to `label:` query.
    *   `-S, --search <query>`: Map to Gerrit native search query.
    *   `-s, --state <string>`: Filter by state: {open|closed|merged|all} (Map to `status:` query).
    *   `-w, --web`: List changes in the web browser.
    *   `--app string`: Filter by GitHub App author
    *   `-q, --jq expression`: Filter JSON output using a jq expression
    *   `--json fields`: Output JSON with the specified fields
    *   `-L, --limit int`: Maximum number of items to fetch (default 30)
    *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
    *   `--help`: Show help for command
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
*   `pr view`: View a change.
    *   `-c, --comments`: View change messages (comments).
    *   `-w, --web`: Open the change in the web browser.
    *   `-q, --jq expression`: Filter JSON output using a jq expression
    *   `--json fields`: Output JSON with the specified fields
    *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
    *   `--help`: Show help for command
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `-a, --assignee <login>`: Assign the change.
    *   `-B, --base <branch>`: Target branch.
    *   `-b, --body <string>`: Commit message body.
    *   `-d, --draft`: Mark change as WIP/Draft (`%wip`).
    *   `-H, --head <branch>`: Source branch or topic.
    *   `-l, --label <name>`: Add labels (like `Code-Review+1`).
    *   `-r, --reviewer <handle>`: Request reviewers.
    *   `-t, --title <string>`: Commit message title.
    *   `-w, --web`: Open the web browser to create a change.
    *   `-F, --body-file file`: Read body text from file (use "-" to read from standard input)
    *   `--dry-run`: Print details instead of creating the PR. May still push git changes.
    *   `-e, --editor`: Skip prompts and open the text editor to write the title and body in. The first line is the title and the remaining text is the body.
    *   `-f, --fill`: Use commit info for title and body
    *   `--fill-first`: Use first commit info for title and body
    *   `--fill-verbose`: Use commits msg+body for description
    *   `-m, --milestone name`: Add the pull request to a milestone by name
    *   `--no-maintainer-edit`: Disable maintainer's ability to modify pull request
    *   `-p, --project title`: Add the pull request to projects by title
    *   `--recover string`: Recover input from a failed run of create
    *   `-T, --template file`: Template file to use as starting body text
    *   `--help`: Show help for command
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format

### Search (`search`)
*   `search prs`: Search for changes.
    *   `--assignee <string>`: Filter by assignee.
    *   `--author <string>`: Filter by author.
    *   `-B, --base <string>`: Filter on base branch name.
    *   `--draft`: Filter based on WIP/draft state.
    *   `-H, --head <string>`: Filter on head branch name.
    *   `--label <strings>`: Filter on label.
    *   `-L, --limit <int>`: Maximum number of results to fetch.
    *   `--merged`: Filter based on merged state.
    *   `--review <string>`: Filter based on review status.
    *   `--review-requested <user>`: Filter on user requested to review.
    *   `--reviewed-by <user>`: Filter on user who reviewed.
    *   `--state <string>`: Filter based on state: {open|closed}.
    *   `-w, --web`: Open the search query in the web browser.
    *   `--app string`: Filter by GitHub App author
    *   `--archived`: Filter based on the repository archived state {true|false}
    *   `--checks string`: Filter based on status of the checks: {pending|success|failure}
    *   `--closed date`: Filter on closed at date
    *   `--commenter user`: Filter based on comments by user
    *   `--comments number`: Filter on number of comments
    *   `--created date`: Filter based on created at date
    *   `--interactions number`: Filter on number of reactions and comments
    *   `--involves user`: Filter based on involvement of user
    *   `-q, --jq expression`: Filter JSON output using a jq expression
    *   `--json fields`: Output JSON with the specified fields
    *   `--language string`: Filter based on the coding language
    *   `--locked`: Filter on locked conversation status
    *   `--match strings`: Restrict search to specific field of issue: {title|body|comments}
    *   `--mentions user`: Filter based on user mentions
    *   `--merged-at date`: Filter on merged at date
    *   `--milestone title`: Filter by milestone title
    *   `--no-assignee`: Filter on missing assignee
    *   `--no-label`: Filter on missing label
    *   `--no-milestone`: Filter on missing milestone
    *   `--no-project`: Filter on missing project
    *   `--order string`: Order of results returned, ignored unless '--sort' flag is specified: {asc|desc} (default "desc")
    *   `--owner strings`: Filter on repository owner
    *   `--project owner/number`: Filter on project board owner/number
    *   `--reactions number`: Filter on number of reactions
    *   `-R, --repo strings`: Filter on repository
    *   `--sort string`: Sort fetched results: {comments|reactions|reactions-+1|reactions--1|reactions-smile|reactions-thinking_face|reactions-heart|reactions-tada|interactions|created|updated} (default "best-match")
    *   `--team-mentions string`: Filter based on team mentions
    *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
    *   `--updated date`: Filter on last updated at date
    *   `--visibility strings`: Filter based on repository visibility: {public|private|internal}
    *   `--help`: Show help for command
*   `search commits`: Search for commits.
    *   `--author <string>`: Filter by author.
    *   `--committer <string>`: Filter by committer.
    *   `--hash <string>`: Filter by commit hash.
    *   `-L, --limit <int>`: Maximum number of commits to fetch.
    *   `-R, --repo <strings>`: Filter on repository.
    *   `--author-date date`: Filter based on authored date
    *   `--author-email string`: Filter on author email
    *   `--author-name string`: Filter on author name
    *   `--committer-date date`: Filter based on committed date
    *   `--committer-email string`: Filter on committer email
    *   `--committer-name string`: Filter on committer name
    *   `-q, --jq expression`: Filter JSON output using a jq expression
    *   `--json fields`: Output JSON with the specified fields
    *   `--merge`: Filter on merge commits
    *   `--order string`: Order of commits returned, ignored unless '--sort' flag is specified: {asc|desc} (default "desc")
    *   `--owner strings`: Filter on repository owner
    *   `--parent string`: Filter by parent hash
    *   `--sort string`: Sort fetched commits: {author-date|committer-date} (default "best-match")
    *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
    *   `--tree string`: Filter by tree hash
    *   `--visibility strings`: Filter based on repository visibility: {public|private|internal}
    *   `-w, --web`: Open the search query in the web browser
    *   `--help`: Show help for command
*   `search repos`: Search for projects.
    *   `-L, --limit <int>`: Maximum number of repositories to fetch.
    *   `--archived`: Filter based on the repository archived state {true|false}
    *   `--created date`: Filter based on created at date
    *   `--followers number`: Filter based on number of followers
    *   `--forks number`: Filter on number of forks
    *   `--good-first-issues number`: Filter on number of issues with the 'good first issue' label
    *   `--help-wanted-issues number`: Filter on number of issues with the 'help wanted' label
    *   `--include-forks string`: Include forks in fetched repositories: {false|true|only}
    *   `-q, --jq expression`: Filter JSON output using a jq expression
    *   `--json fields`: Output JSON with the specified fields
    *   `--language string`: Filter based on the coding language
    *   `--license strings`: Filter based on license type
    *   `--match strings`: Restrict search to specific field of repository: {name|description|readme}
    *   `--number-topics number`: Filter on number of topics
    *   `--order string`: Order of repositories returned, ignored unless '--sort' flag is specified: {asc|desc} (default "desc")
    *   `--owner strings`: Filter on owner
    *   `--size string`: Filter on a size range, in kilobytes
    *   `--sort string`: Sort fetched repositories: {forks|help-wanted-issues|stars|updated} (default "best-match")
    *   `--stars number`: Filter on number of stars
    *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
    *   `--topic strings`: Filter on topic
    *   `--updated date`: Filter on last updated at date
    *   `--visibility strings`: Filter based on visibility: {public|private|internal}
    *   `-w, --web`: Open the search query in the web browser
    *   `--help`: Show help for command

### Repository (`repo`)
Gerrit "Projects" are equivalent to Repositories.
*   `repo create`: Create a new project.
    *   `-d, --description <string>`: Description of the project.
    *   `-c, --clone`: Clone the new project to the current directory.
    *   `--add-readme`: Add a README file to the new repository
    *   `--disable-issues`: Disable issues in the new repository
    *   `--disable-wiki`: Disable wiki in the new repository
    *   `-g, --gitignore string`: Specify a gitignore template for the repository
    *   `-h, --homepage URL`: Repository home page URL
    *   `--include-all-branches`: Include all branches from template repository
    *   `--internal`: Make the new repository internal
    *   `-l, --license string`: Specify an Open Source License for the repository
    *   `--private`: Make the new repository private
    *   `--public`: Make the new repository public
    *   `--push`: Push local commits to the new repository
    *   `-r, --remote string`: Specify remote name for the new repository
    *   `-s, --source string`: Specify path to local repository to use as source
    *   `-t, --team name`: The name of the organization team to be granted access
    *   `-p, --template repository`: Make the new repository based on a template repository
    *   `--help`: Show help for command
*   `repo clone`: Clone a Gerrit project using `git clone`.
    *   `<repository>`: Repository/project to clone.
    *   `[<directory>]`: Directory to clone into.
    *   `--no-upstream`: Do not add an upstream remote when cloning a fork
    *   `-u, --upstream-remote-name string`: Upstream remote name when cloning a fork (default "upstream")
    *   `--help`: Show help for command
*   `repo archive`: Archive a project (Set state to read-only).
    *   `-y, --yes`: Skip the confirmation prompt
    *   `--help`: Show help for command
*   `repo delete`: Delete a project.
    *   `--yes`: Confirm deletion without prompting.
    *   `--help`: Show help for command
*   `repo edit`: Edit repository settings.
    *   `-d, --description <string>`: Description of the repository.
    *   `--default-branch <name>`: Set the default branch name (`HEAD`).
    *   `--accept-visibility-change-consequences`: Accept the consequences of changing the repository visibility
    *   `--add-topic strings`: Add repository topic
    *   `--allow-forking`: Allow forking of an organization repository
    *   `--allow-update-branch`: Allow a pull request head branch that is behind its base branch to be updated
    *   `--delete-branch-on-merge`: Delete head branch when pull requests are merged
    *   `--enable-advanced-security`: Enable advanced security in the repository
    *   `--enable-auto-merge`: Enable auto-merge functionality
    *   `--enable-discussions`: Enable discussions in the repository
    *   `--enable-issues`: Enable issues in the repository
    *   `--enable-merge-commit`: Enable merging pull requests via merge commit
    *   `--enable-projects`: Enable projects in the repository
    *   `--enable-rebase-merge`: Enable merging pull requests via rebase
    *   `--enable-secret-scanning`: Enable secret scanning in the repository
    *   `--enable-secret-scanning-push-protection`: Enable secret scanning push protection in the repository. Secret scanning must be enabled first
    *   `--enable-squash-merge`: Enable merging pull requests via squashed commit
    *   `--enable-wiki`: Enable wiki in the repository
    *   `-h, --homepage URL`: Repository home page URL
    *   `--remove-topic strings`: Remove repository topic
    *   `--squash-merge-commit-message string`: The default value for a squash merge commit message: {default|pr-title|pr-title-commits|pr-title-description}
    *   `--template`: Make the repository available as a template repository
    *   `--visibility string`: Change the visibility of the repository to {public,private,internal}
    *   `--help`: Show help for command
*   `repo set-default`: Configure default repository for this directory.
    *   `-v, --view`: View the current default repository.
    *   `-u, --unset`: Unset the current default repository
    *   `--help`: Show help for command
*   `repo sync`: Sync a repository (Fetch/rebase).
    *   `-b, --branch <string>`: Branch to sync.
    *   `-s, --source <string>`: Source repository.
    *   `--force`: Hard reset the branch of the destination repository to match the source repository
    *   `--help`: Show help for command
*   `repo unarchive`: Unarchive a project (Set state to active).
    *   `-y, --yes`: Skip the confirmation prompt
    *   `--help`: Show help for command

### Authentication (`auth`)
*   `auth login`: Authenticate with Gerrit (using HTTP passwords or OAuth flows).
    *   `-h, --hostname <string>`: The hostname of the Gerrit instance to authenticate with.
    *   `-p, --git-protocol <string>`: The protocol to use for git operations: {ssh|https}.
    *   `-w, --web`: Open a browser to authenticate.
    *   `--with-token`: Read token from standard input.
    *   `-c, --clipboard`: Copy one-time OAuth device code to clipboard
    *   `--insecure-storage`: Save authentication credentials in plain text instead of credential store
    *   `-s, --scopes strings`: Additional authentication scopes to request
    *   `--skip-ssh-key`: Skip generate/upload SSH key prompt
    *   `--help`: Show help for command
*   `auth logout`: Remove authentication credentials.
    *   `-h, --hostname <string>`: The hostname of the Gerrit instance to log out of.
    *   `-u, --user <string>`: The account to log out of.
    *   `--help`: Show help for command
*   `auth status`: Display active account and authentication state.
    *   `-h, --hostname <string>`: Check only a specific hostname's auth status.
    *   `-t, --show-token`: Display the auth token.
    *   `-a, --active`: Display the active account only
    *   `--jq expression`: Filter JSON output using a jq expression
    *   `--json fields`: Output JSON with the specified fields
    *   `--template string`: Format JSON output using a Go template; see "gh help formatting"
    *   `--help`: Show help for command
*   `auth refresh`: Refresh authentication credentials.
    *   `-h, --hostname <string>`: The GitHub host to use for authentication.
    *   `-s, --scopes <strings>`: Additional authentication scopes.
    *   `-c, --clipboard`: Copy one-time OAuth device code to clipboard
    *   `--insecure-storage`: Save authentication credentials in plain text instead of credential store
    *   `-r, --remove-scopes strings`: Authentication scopes to remove from gh
    *   `--reset-scopes`: Reset authentication scopes to the default minimum set of scopes
    *   `--help`: Show help for command
*   `auth setup-git`: Configure git to use Gerrit authentication.
    *   `-h, --hostname <string>`: The hostname to configure git for.
    *   `-f, --force --hostname`: Force setup even if the host is not known. Must be used in conjunction with --hostname
    *   `--help`: Show help for command
*   `auth switch`: Switch active account.
    *   `-h, --hostname <string>`: The hostname of the Gerrit instance.
    *   `-u, --user <string>`: The account to switch to.
    *   `--help`: Show help for command
*   `auth token`: Print the authentication token.
    *   `-h, --hostname <string>`: The hostname of the Gerrit instance.
    *   `-u, --user string`: The account to output the token for
    *   `--help`: Show help for command

### Miscellaneous
*   `browse`: Open a change in the web browser.
    *   `-b, --branch <string>`: Select another branch.
    *   `-c, --commit <string>`: Select another commit.
    *   `-n, --no-browser`: Print destination URL instead of opening the browser.
    *   `-R, --repo <repo>`: Select another project.
    *   `-a, --actions`: Open repository actions
    *   `--blame`: Open blame view for a file
    *   `-p, --projects`: Open repository projects
    *   `-r, --releases`: Open repository releases
    *   `-s, --settings`: Open repository settings
    *   `-w, --wiki`: Open repository wiki
    *   `--help`: Show help for command
*   `alias`: Create command shortcuts for `gh-for-gerrit`.
    *   `delete`: Delete set aliases.
        *   `--all`: Delete all aliases
        *   `--help`: Show help for command
    *   `import`: Import aliases from a YAML file.
        *   `--clobber`: Overwrite existing aliases of the same name
        *   `--help`: Show help for command
    *   `list`: List your aliases.
        *   `--help`: Show help for command
    *   `set`: Create a shortcut for a command.
        *   `--clobber`: Overwrite existing aliases of the same name
        *   `-s, --shell`: Declare an alias to be passed through a shell interpreter
        *   `--help`: Show help for command
    *   `--help`: Show help for command
*   `api`: Make authenticated REST API requests directly to the Gerrit instance.
    *   `<endpoint>`: API endpoint to call.
    *   `-F, --field <key=value>`: Add a typed parameter.
    *   `-H, --header <key:value>`: Add a HTTP request header.
    *   `--hostname <string>`: The Gerrit hostname for the request.
    *   `-i, --include`: Include HTTP response status line and headers.
    *   `--input <file>`: The file to use as body for the HTTP request.
    *   `-X, --method <string>`: The HTTP method for the request.
    *   `-f, --raw-field <key=value>`: Add a string parameter.
    *   `--cache duration`: Cache the response, e.g. "3600s", "60m", "1h"
    *   `-q, --jq string`: Query to select values from the response using jq syntax
    *   `--paginate`: Make additional HTTP requests to fetch all pages of results
    *   `-p, --preview strings`: Opt into GitHub API previews (names should omit '-preview')
    *   `--silent`: Do not print the response body
    *   `--slurp`: Use with "--paginate" to return an array of all pages of either JSON arrays or objects
    *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
    *   `--verbose`: Include full HTTP request and response in the output
    *   `--help`: Show help for command
*   `completion`: Generate shell completion scripts.
    *   `-s, --shell <string>`: Shell type: {bash|zsh|fish|powershell}.
    *   `--help`: Show help for command
*   `config`: Manage configuration for `gh-for-gerrit`.
    *   `clear-cache`: Clear the cli cache.
        *   `--help`: Show help for command
    *   `get`: Print the value of a given configuration key.
        *   `-h, --host string`: Get per-host setting
        *   `--help`: Show help for command
    *   `list`: Print a list of configuration keys and values.
        *   `-h, --host string`: Get per-host configuration
        *   `--help`: Show help for command
    *   `set`: Update configuration with a value.
        *   `-h, --host string`: Set per-host setting
        *   `--help`: Show help for command
    *   `--help`: Show help for command
*   `label`: Manage Gerrit review labels.
    *   `clone`: Clones labels from one repository to another.
        *   `-f, --force`: Overwrite labels in the destination repository
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `create`: Create a new label.
        *   `-c, --color string`: Color of the label
        *   `-d, --description string`: Description of the label
        *   `-f, --force`: Update the label color and description if label already exists
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `delete`: Delete a label from a repository.
        *   `--yes`: Confirm deletion without prompting
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `edit`: Edit a label.
        *   `-c, --color string`: Color of the label
        *   `-d, --description string`: Description of the label
        *   `-n, --name string`: New name of the label
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `list`: List labels in a repository.
        *   `-q, --jq expression`: Filter JSON output using a jq expression
        *   `--json fields`: Output JSON with the specified fields
        *   `-L, --limit int`: Maximum number of labels to fetch (default 30)
        *   `--order string`: Order of labels returned: {asc|desc} (default "asc")
        *   `-S, --search string`: Search label names and descriptions
        *   `--sort string`: Sort fetched labels: {created|name} (default "created")
        *   `-t, --template string`: Format JSON output using a Go template; see "gh help formatting"
        *   `-w, --web`: List labels in the web browser
        *   `--help`: Show help for command
        *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `--help`: Show help for command
*   `gpg-key`: Manage GPG keys.
    *   `add`: Add a GPG key to your Gerrit account.
        *   `-t, --title string`: Title for the new key
        *   `--help`: Show help for command
    *   `delete`: Delete a GPG key from your Gerrit account.
        *   `-y, --yes`: Skip the confirmation prompt
        *   `--help`: Show help for command
    *   `list`: Lists GPG keys in your Gerrit account.
        *   `--help`: Show help for command
    *   `--help`: Show help for command
*   `ssh-key`: Manage SSH keys.
    *   `add`: Add an SSH key to your Gerrit account.
        *   `-t, --title string`: Title for the new key
        *   `--type string`: Type of the ssh key: {authentication|signing} (default "authentication")
        *   `--help`: Show help for command
    *   `delete`: Delete an SSH key from your Gerrit account.
        *   `-y, --yes`: Skip the confirmation prompt
        *   `--help`: Show help for command
    *   `list`: Lists SSH keys in your Gerrit account.
        *   `--help`: Show help for command
    *   `--help`: Show help for command

## `gh` commands not applicable to Gerrit

These commands relate to GitHub-specific features that do not have a direct equivalent in Gerrit, or are outside the scope of Gerrit's core code review functionality.

*   `search code`: Search for code.
*   `search issues`: Search for issues.
*   `codespace`: GitHub Codespaces.
*   `gist`: GitHub Gists.
*   `issue`: GitHub Issues (Gerrit is for code review, usually integrated with external issue trackers).
*   `org`: GitHub Organizations (Gerrit uses a different project hierarchy/groups model).
*   `project`: GitHub Projects (Kanban boards).
*   `release`: GitHub Releases.
*   `cache`: GitHub Actions Caches.
*   `run`: GitHub Actions Workflow Runs.
*   `workflow`: GitHub Actions Workflows.
*   `agent-task`: GitHub Copilot agent tasks.
*   `attestation`: Artifact attestations.
*   `copilot`: GitHub Copilot integrations.
*   `extension`: `gh` CLI extensions.
*   `licenses`: GitHub repository license detection.
*   `preview`: GitHub preview features.
*   `ruleset`: GitHub repository rulesets (Gerrit handles permissions and submit rules differently).
*   `secret`: GitHub Actions secrets.
*   `status`: GitHub system status.
*   `variable`: GitHub Actions variables.
*   `pr lock`: Lock conversation (Gerrit has no direct equivalent).
    *   `-r, --reason string`: Optional reason for locking conversation (off_topic, resolved, spam, too_heated).
    *   `--help`: Show help for command
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
*   `pr unlock`: Unlock conversation.
    *   `--help`: Show help for command
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
*   `repo autolink`: Manage autolink references.
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `--help`: Show help for command
*   `repo deploy-key`: Manage deploy keys in a repository.
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `--help`: Show help for command
*   `repo fork`: Create a fork of a repository (Gerrit operates on a centralized model).
    *   `--clone`: Clone the fork
    *   `--default-branch-only`: Only include the default branch in the fork
    *   `--fork-name string`: Rename the forked repository
    *   `--org string`: Create the fork in an organization
    *   `--remote`: Add a git remote for the fork
    *   `--remote-name string`: Specify the name for the new remote (default "origin")
    *   `--help`: Show help for command
*   `repo gitignore`: Manage gitignore templates.
    *   `--help`: Show help for command
*   `repo license`: Explore repository licenses.
    *   `--help`: Show help for command
*   `repo rename`: Rename a repository (Gerrit requires backend filesystem modifications).
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `-y, --yes`: Skip the confirmation prompt
    *   `--help`: Show help for command
EPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `--help`: Show help for command
*   `repo deploy-key`: Manage deploy keys in a repository.
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `--help`: Show help for command
*   `repo fork`: Create a fork of a repository (Gerrit operates on a centralized model).
    *   `--clone`: Clone the fork
    *   `--default-branch-only`: Only include the default branch in the fork
    *   `--fork-name string`: Rename the forked repository
    *   `--org string`: Create the fork in an organization
    *   `--remote`: Add a git remote for the fork
    *   `--remote-name string`: Specify the name for the new remote (default "origin")
    *   `--help`: Show help for command
*   `repo gitignore`: Manage gitignore templates.
    *   `--help`: Show help for command
*   `repo license`: Explore repository licenses.
    *   `--help`: Show help for command
*   `repo rename`: Rename a repository (Gerrit requires backend filesystem modifications).
    *   `-R, --repo [HOST/]OWNER/REPO`: Select another repository using the [HOST/]OWNER/REPO format
    *   `-y, --yes`: Skip the confirmation prompt
    *   `--help`: Show help for command
