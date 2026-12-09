# Production release (MEP)

Prepares a production release of a Squadron project with a merge-based git flow: release branch from `main`, features merged into it, pull request to `main`, then tag, cleanup and `main` merged into `staging`.

## Use

- **MEP** in an agent's toolbar opens the panel. For each project, enter once its Jira project key (`RM`) and the status that means "ready for production" in that project. The tickets are those of this project, in this status, and assigned to you:

  ```
  project = RM AND status = "<status>" AND assignee = currentUser()
  ```

  Optionally, for the Jira update after the release: the status the tickets go to, and the product owner they are assigned to (name or e-mail, looked up in Jira when you enter it).

  The panel lists the tickets this query finds, with a link to each in Jira. You can add a ticket outside the query by its key, and remove it: the agent gets the added tickets with the others, and they are cleared once the agent starts. When several people match the product owner, the panel shows one button per person.

  Optionally too, **Deployment specifics**: free text for what this project's release needs beyond the procedure, such as a manual step after the pipeline or checks before Jira. The agent gets it after the procedure, in a block of its own, and it takes precedence where it adds to the procedure: when it sets conditions after the pipeline succeeded, the Jira update, the tag and the cleanup wait for them. Left empty, the agent gets the procedure as is.

- **Prepare the release** opens New agent. The agent:
  1. searches Jira with the `jira_search` tool of the Jira extension, checks that each `feature/<ticket>` exists on `origin` and is already in `staging`, shows you the list and waits for your go (you can drop tickets);
  2. creates `release/YYYYMMDD_HHmm` from `origin/main`, merges each feature with `--no-ff`, resolves conflicts with you, pushes;
  3. opens the pull request release → `main` with your account (`create_pull`) and waits for **you** to merge it with "Merge commit": that merge starts the production deployment;
  4. follows the Bitbucket Pipelines run of the merge commit with the extension's `mep_pipeline` tool: it gives you its link at once, shows the run on the agent's row in Squadron (a chip you click to open it), tells you when the running step changes, and stops if the run fails;
  5. once the deployment has succeeded, calls the extension's `mep_update_tickets` tool once: it comments on each delivered ticket ("Mis en production le …"), moves it to the status after the release and assigns it to the PO, and reports one line per ticket;
  6. deletes the release branch, puts the annotated tag `release/YYYYMMDD_HHmm` on `main`, deletes the delivered features, and opens the pull request `main` → `staging` (or `post-mep/…` on conflict).

  Never a rebase, squash or force push on a shared branch. The procedure given to the agent is [src/process.md](src/process.md).

## What it asks Squadron for

- **A Jira account** of its own (site, e-mail, API token), in Settings › Extensions › Production release, to list the tickets of the release, find the PO and update the tickets after the release. The token stays in Squadron's keyring; requests only go to that site. Without it, the release works and the agent tells you to update Jira yourself.
- **A Bitbucket account**, to follow the deployment pipeline: server `api.bitbucket.org`, your Atlassian e-mail and an API token with scopes for Bitbucket (`read:user:bitbucket`, `read:repository:bitbucket`, `read:pipeline:bitbucket`), read only. Without it, the agent asks you to tell it when the deployment has succeeded.
- **The tools `mep_pipeline` and `mep_update_tickets`** for agents, which Claude Code asks you to allow at each call.

No program and no other host. It keeps each project's settings in its state. The agent reads Jira through the Jira extension, runs `git` in its terminal and opens pull requests through Squadron, each with your approval.

## Build

```sh
rustup target add wasm32-wasip2
cargo test
cargo build --release --target wasm32-wasip2
```

The panel test runs the page in Chromium with a fake `window.squadron`; it needs `playwright-core` and its Chromium:

```sh
NODE_PATH=<folder holding playwright-core> node tests/panel.mjs
```

Then in Squadron: Settings › Extensions › Add an extension › A folder on this computer.
