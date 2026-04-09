# gh-for-gerrit

`gh-for-gerrit` is a command-line interface (CLI) tool designed to bring the familiar, intuitive experience of the GitHub CLI (`gh`) to [Gerrit Code Review](https://www.gerritcodereview.com/). 

The goal is to provide seamless workflows for managing changes, reviews, and projects on Gerrit using commands inspired by `gh`, reducing context switching and improving developer productivity for teams using Gerrit.

## Gerrit REST API

This tool interacts with Gerrit instances via the [Gerrit REST API](https://gerrit-review.googlesource.com/Documentation/rest-api.html).

## Implementation Choices

*   **Language**: Rust, chosen for its performance, memory safety, and excellent CLI ecosystem.
*   **Safety**: The project strictly forbids `unsafe` code (`#![forbid(unsafe_code)]`).
*   **CLI Parsing**: `clap` with the `derive` feature is used for robust, declarative command-line argument parsing.
*   **Async/HTTP**: `tokio` and `reqwest` handle asynchronous HTTP requests to the Gerrit API.
*   **Serialization**: `serde` and `serde_json` process API requests and responses.
*   **Error Handling**: `anyhow` is used for flexible and concise error management.

## GitHub CLI (`gh`) Reference

For inspiration and feature comparison, here are resources for the official GitHub CLI:
*   [GitHub CLI Manual](https://cli.github.com/manual/)
*   [List of `gh` Commands](https://cli.github.com/manual/gh)
*   [GitHub CLI Examples](https://cli.github.com/manual/examples)

See [docs/cli-design.md](docs/cli-design.md) for a detailed breakdown of which `gh` commands map to Gerrit and which are not applicable.

## Implemented Features

*   `gh pr list` -> List open changes.
*   `gh pr create` -> Create a new change.
*   `gh pr view <id>` -> View change details.
*   `gh pr checkout <id>` -> Check out a change in git.
*   `gh pr review <id>` -> Add a review/vote to a change.
*   `gh pr comment <id>` -> Add a comment to a change.
*   `gh pr edit <id>` -> Edit a change's metadata (title, body, reviewers, assignees, labels/hashtags).
*   `gh pr ready <id>` -> Mark a WIP (Work In Progress) change as ready for review.
*   `gh pr revert <id>` -> Revert a submitted change.
*   `gh pr close <id>` -> Abandon a change.
*   `gh pr reopen <id>` -> Restore an abandoned change.
*   `gh pr checks <id>` -> View the status of checks (Gerrit submit requirements).
*   `gh pr diff <id>` -> View changes in a pull request.
*   `gh pr merge <id>` -> Submit a change.
*   `gh pr status` -> Show status of relevant open changes.
*   `gh pr update-branch <id>` -> Rebase a change on top of its destination branch.
*   `gh search prs <query>` -> Search for Gerrit changes using Gerrit's query syntax.
*   `gh search commits <query>` -> Search for commits by querying changes and extracting their current revisions.
*   `gh search repos <query>` -> Search for Gerrit projects using Gerrit's query syntax.
*   `gh browse <id>` -> Open a Gerrit change in the web browser.
*   `gh repo clone [<repository>] [<directory>]` -> Clone a Gerrit project using `git clone`.
*   `gh repo create <name>` -> Create a new Gerrit project.
*   `gh repo list` -> List Gerrit projects.
*   `gh repo delete [<name>]` -> Delete a project.
*   `gh repo archive [<name>]` -> Archive a project (set state to read-only).
*   `gh repo unarchive [<name>]` -> Unarchive a project (set state to active).
*   `gh repo edit [<name>]` -> Edit project settings (description, default branch).
*   `gh repo view [<name>]` -> View project details (name inferred from git remote if omitted).
*   `gh gpg-key add [<key-file>]` -> Add a GPG key to your Gerrit account.
*   `gh gpg-key delete <key-id>` -> Delete a GPG key.
*   `gh gpg-key list` -> List your GPG keys.
*   `gh ssh-key add [<key-file>]` -> Add an SSH key to your Gerrit account.
*   `gh ssh-key delete <key-id>` -> Delete an SSH key.
*   `gh ssh-key list` -> List your SSH keys.
*   `gh auth login` -> Authenticate with Gerrit using HTTP passwords.
*   `gh auth status` -> Check authentication status (GERRIT_USERNAME/GERRIT_PASSWORD env vars).
*   `gh label clone <source-repository> [--force] [--repo <dest>]` -> Clones review labels from one project to another.
*   `gh label create <name> [--color <string>] [--description <string>] [--force] [--repo <dest>]` -> Create a new review label.
*   `gh label edit <name> [--color <string>] [--description <string>] [--name <new-name>] [--repo <dest>]` -> Edit a review label.
*   `gh label delete <name> [--yes] [--repo <dest>]` -> Delete a review label.
*   `gh label list [--search <query>] [--limit <n>] [--order <asc|desc>] [--repo <dest>]` -> List labels in a repository.
*   `gh api <endpoint>` -> Make authenticated REST API requests directly to the Gerrit instance.

## Testing Strategy

### Unit Tests
Core logic such as string truncation and data formatting is verified using standard Rust `#[test]` modules located within the relevant source files.

### Integration Tests
The project employs a robust integration testing strategy to verify real-world compatibility with Gerrit:

*   **Docker Requirement**: Integration tests require `docker` to be installed and runnable by the current user without `sudo`. They pull the official Gerrit Docker image, `gerritcodereview/gerrit` (see the [Docker Hub page](https://hub.docker.com/r/gerritcodereview/gerrit) for documentation).
*   **Workflow**:
    1.  Each integration test spawns a fresh, isolated Gerrit container.
    2.  The test waits for the Gerrit REST API to become responsive.
    3.  The test generates an HTTP password for the default `admin` user via the REST API and dynamically creates a `.gitcookies` file.
    4.  The CLI tool is executed against this live instance using the generated `.gitcookies` to verify the behavior of the command.
*   **Architecture**:
    *   `tests/common/mod.rs`: Contains the `GerritContainer` struct and shared container management/setup code.
    *   `tests/*_test.rs`: Each implemented command (e.g., `pr list`, `search prs`) has its own dedicated integration test file. Because Cargo compiles each integration test file as a separate crate, running `cargo test` spins up concurrent Gerrit containers, testing all commands simultaneously for speed.

## Codebase Organization

The codebase is structured to scale cleanly as more commands are added, with each major command getting its own directory/file:

*   `src/cli.rs`: Defines the command-line interface using `clap`.
*   `src/client.rs`: Contains the `GerritClient` for interacting with the REST API. It supports `fetch_json` (GET), `fetch_raw` (GET raw response body for endpoints that return base64 text, like `/patch`), `put_json`, `post_json`, and `delete_json` methods to cover REST API requirements.
*   `src/models.rs`: Defines the JSON data models and shared utilities. Models have been updated to parse the `revisions` map (via `?o=CURRENT_REVISION`) to support git ref lookups for checkout commands, and `CommitInfo` for parsing full commit messages. `ChangeInfo` has also been updated with `mergeable` to track conflict status, though note that `mergeable` may not be present in list queries (`GET /changes/?q=...`) and might require fetching individual change details.
*   `src/commands/`: Contains the implementations for each command.
    *   `src/commands/pr/`: Handles `pr` subcommands (`list`, `view`, `checkout`, `review`, `edit`, `diff`).
    *   `src/commands/search/`: Handles `search` subcommands (`prs`).
    *   `src/commands/browse.rs`: Handles the top-level `browse` command.
*   `src/main.rs`: The main entry point that wires the CLI parser to the command implementations.

### Important Architectural Discoveries
*   **Change Creation via API**: While GitHub CLI allows creating pull requests directly from an uploaded branch using `gh pr create`, doing so on Gerrit natively relies on `git push`. Creating a change via the Gerrit REST API (`POST /changes/`) inherently creates an empty change (without uploading a tree), which requires subsequent API calls or manual git pushes to populate with files. We emulate `pr create` by using the `POST /changes/` endpoint to create a change draft.
*   **Project State (Archiving)**: Gerrit manages project lifecycle states (like archiving or unarchiving) via the `PUT /projects/{project-name}/config` REST endpoint. Setting `"state": "READ_ONLY"` effectively archives a project, while `"state": "ACTIVE"` unarchives it.
*   **Project Name Inference**: The logic for inferring the current Gerrit project name from standard git remotes (handling schemes and `/a/` prefixes) is centralized in `src/commands/repo/mod.rs` as `get_current_project_from_git` and `extract_project_name`, allowing easy reuse across commands like `repo view`, `repo archive`, and `repo unarchive`.
*   **Gerrit Checks vs Submit Requirements**: Gerrit 3.6+ utilizes Submit Requirements to define passing/failing state for a change rather than explicit CI "checks". Future commands mapping to check status (e.g., `pr checks`) should poll `/changes/{id}/detail?o=SUBMIT_REQUIREMENTS` and map `SATISFIED`/`UNSATISFIED` to `pass`/`fail` respectively, treating `NOT_APPLICABLE` and `OVERRIDDEN` as skipped/passing.
*   **Polling vs Watching**: Since Gerrit does not provide a standard stream for CI checks out of the box, `gh pr checks --watch` is implemented as a simple polling loop using `tokio::time::sleep`.
*   **Authenticated Endpoints**: The `GerritClient`'s request methods automatically prepend `/a/` to paths if authentication credentials are provided and the path doesn't already start with it. This allows command implementations to use standard unauthenticated endpoint paths (e.g., `/changes/{}/abandon`), while the client seamlessly handles authentication routing.
*   **Update-Branch**: The `gh pr update-branch` command is implemented via Gerrit's `POST /changes/{id}/rebase` API, as Gerrit changes are updated exclusively by rebasing (merge commits from updates aren't natively supported in the same way as GitHub).
*   **Revert Commit Messages**: The Gerrit REST API's `RevertInput` only takes a single `message` string rather than a separate title and body. To maintain compatibility with GitHub CLI's `--title` and `--body` flags, `gh pr revert` combines them. If only `--body` is provided, the CLI first fetches the change to prepend `Revert "{subject}"` so the resulting commit message retains context.
*   **Git Remote Parsing**: Gerrit project names frequently contain slashes (e.g. `platform/frameworks/base`). When inferring the current project from `git config --get remote.origin.url`, the CLI carefully strips the scheme (`https://`, `ssh://`) and the `/a/` authenticated prefix without breaking slash-separated project names.
*   **Project Queries vs Lists**: The Gerrit REST API returns a dictionary (`BTreeMap<String, ProjectInfo>`) when listing projects via `GET /projects/` (used by `repo list`), but it returns an array (`Vec<ProjectInfo>`) when querying with the `query` parameter via `GET /projects/?query=` (used by `search repos`). Also, the query endpoint's returned array natively includes project descriptions without requiring the `d=1` query flag.
*   **Editing Repository HEAD**: When setting the default branch (`HEAD`) for a repository via `PUT /projects/{project-name}/HEAD`, Gerrit enforces that the target branch (e.g., `refs/heads/main`) must already exist. If it does not exist, the API returns `422 Unprocessable Entity: Ref Not Found`. When testing `repo edit` integration against newly created repositories, we had to rely on branches generated by `create_empty_commit` (like `refs/heads/master`).
*   **Plugins in Integration Tests**: The `gerritcodereview/gerrit` Docker image comes with many core plugins pre-installed and enabled, including the `delete-project` plugin. This means commands that depend on these plugins (e.g., `repo delete` using `DELETE /projects/{project-name}`) can be integration tested without any custom container setup.
*   **Labels Endpoint Output**: The Gerrit REST API endpoint `GET /projects/{project-name}/labels/` returns a JSON array of `LabelDefinitionInfo` objects (`Vec<LabelDefinitionInfo>`), rather than a dictionary keyed by label name.
*   **Search Commits**: Gerrit does not have a global `/commits/` API endpoint. To implement `gh search commits`, the CLI queries changes using `GET /changes/?q={query}` with the `o=CURRENT_REVISION` and `o=CURRENT_COMMIT` options, and then extracts the `commit` information from the current revision of each matching change.
*   **Label Creation Values**: When creating a new label via `PUT /projects/{project-name}/labels/{label-name}`, Gerrit requires the `values` map to be populated. Omitting it results in a `400 Bad Request: values are required`. To implement label creation seamlessly, the CLI provides a set of default dummy values (e.g. `0`, `-1`, `+1`) during creation.
*   **Label Deletion**: When deleting a label via `DELETE /projects/{project-name}/labels/{label-name}`, the API returns `204 No Content`. The `delete_json` client method successfully parses this as an empty JSON object (`serde_json::Value::Null`).
*   **Label Editing**: Both label creation and editing use the `PUT /projects/{project-name}/labels/{label-name}` endpoint. To rename a label during an edit, the `name` field in the JSON body is populated with the new name. Gerrit does not natively support label colors, so the `--color` flag is accepted for CLI compatibility but ignored by the API payload.
*   **GPG Keys**: The Gerrit REST API accepts a JSON array of raw GPG public key strings under the `"add"` field for `POST /accounts/self/gpgkeys`. We read from a file or stdin and pass the raw string. Gerrit does not natively store titles for GPG keys, so `--title` is ignored.
*   **Label Listing**: The Gerrit REST API `GET /projects/{project-name}/labels/` does not expose the creation time or last updated time of labels. Therefore, when `gh label list` is invoked with `--sort created` (which is the default in `gh`), it defaults to sorting alphabetically by name.
*   **Raw API Requests (`api`)**: Implementing `gh api` required exposing a `request_builder` method on `GerritClient` to allow constructing raw requests with custom HTTP methods, headers, and query parameters directly, bypassing the strict JSON serialization bounds of the other helper methods. It also required careful emulation of `gh`'s behavior where `GET` requests with payload data (`--field` or `--raw-field`) are automatically promoted to `POST` unless explicitly overriden via `-X GET`.
*   **Auth Login**: `gh auth login` on Gerrit verifies HTTP credentials by calling `GET /a/accounts/self`. Since Gerrit uses Basic Auth instead of a single bearer token, the CLI's `--with-token` flag expects `<username>:<password>` on stdin, which it parses and automatically saves to `~/.gitcookies` upon successful verification.
*   **Repo Clone Authentication**: When implementing `gh repo clone`, we proxy the call to the system's `git clone` command. To ensure it correctly authenticates against Gerrit via HTTP, the CLI injects the `-c http.cookiefile=...` parameter directly if a valid `GIT_COOKIES_PATH` (or `~/.gitcookies`) is found. `GIT_TERMINAL_PROMPT=0` and `-c credential.helper=` are also passed to prevent `git clone` from hanging in headless or test environments if authentication fails.

*   **SSH Keys**: The Gerrit REST API for adding SSH keys (`POST /accounts/self/sshkeys`) requires the raw SSH public key text to be passed as a plain text string in the request body with `text/plain` content type, unlike GPG keys which use a JSON wrapper (`{"add": ["..."]}`). We use the `request_builder` method to send raw text.

## Planned Features (Inspired by `gh`)

> **Developer Note**: When implementing a new command, please consult the help string of the equivalent `gh` command (e.g., `gh help pr view` or the [manual](https://cli.github.com/manual/gh)) and try to match its arguments and flags as closely as possible to maintain a familiar user experience.
