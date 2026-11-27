# Production release (MEP)

Prepares a production release of a Squadron project with a merge-based git flow: release branch from `main`, features merged into it, pull request to `main`, then tag, cleanup and `main` merged into `staging`.

## Use

- **MEP** in an agent's toolbar opens the panel. For each project, enter once its Jira project key (`RM`) and the status that means "ready for production" in that project. The tickets are those of this project, in this status, and assigned to you:

  ```
  project = RM AND status = "<status>" AND assignee = currentUser()
  ```

  Optionally, for the Jira update after the release: the status the tickets go to, and the product owner they are assigned to (name or e-mail, looked up in Jira when you enter it).

- **Prepare the release** opens New agent. The agent:
  1. searches Jira with the `jira_search` tool of the Jira extension, checks that each `feature/<ticket>` exists on `origin` and is already in `staging`, shows you the list and waits for your go (you can drop tickets);
  2. creates `release/YYYYMMDD_HHmm` from `origin/main`, merges each feature with `--no-ff`, resolves conflicts with you, pushes;
  3. opens the pull request release → `main` with your account (`create_pull`) and waits for **you** to merge it with "Merge commit": that merge deploys production;
  4. right after the merge, calls the extension's `mep_update_tickets` tool once: it comments on each delivered ticket ("Mis en production le …"), moves it to the status after the release and assigns it to the PO, and reports one line per ticket;
  5. deletes the release branch, puts the annotated tag `release/YYYYMMDD_HHmm` on `main`, deletes the delivered features, and opens the pull request `main` → `staging` (or `post-mep/…` on conflict).

  Never a rebase, squash or force push on a shared branch. The procedure given to the agent is [src/process.md](src/process.md).

## What it asks Squadron for

- **A Jira account** of its own (site, e-mail, API token), in Settings › Extensions › Production release, for the update after the release and to find the PO. The token stays in Squadron's keyring; requests only go to that site. Without it, the release works and the agent tells you to update Jira yourself.
- **The tool `mep_update_tickets`** for agents, which Claude Code asks you to allow at each call.

No program and no other host. It keeps each project's settings in its state. The agent reads Jira through the Jira extension, runs `git` in its terminal and opens pull requests through Squadron, each with your approval.

## Build

```sh
rustup target add wasm32-wasip2
cargo test
cargo build --release --target wasm32-wasip2
```

Then in Squadron: Settings › Extensions › Add an extension › A folder on this computer.
