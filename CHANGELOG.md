## 0.3.0 · 2026-12-03

- Deployment specifics: a free text per project in the Production release panel, for what its release needs beyond the procedure, such as a manual step after the pipeline or checks before Jira.
- The agent gets it with the procedure and follows it first where it adds to it: when it sets conditions after the pipeline succeeded, the Jira update, the tag and the cleanup wait for them. Left empty, nothing changes.

## 0.2.0 · 2026-11-30

- After your merge, the agent follows the Bitbucket deployment pipeline: it gives you its link, shows the run on its row in Squadron, and tells you when the running step changes.
- Jira is updated, and main tagged and cleaned, only once the deployment has succeeded. If it fails, the agent shows you the failed step and waits for you.
- A Bitbucket account (server api.bitbucket.org, read-only API token) joins the Jira sites in Settings › Extensions › Production release.

## 0.1.0 · 2026-11-27

- First version: for each project, its Jira key and the status that means ready for production.
- Prepare the release opens an agent that lists your tickets in that status, checks their features went through staging, and waits for your go.
- The agent creates the release from main, merges the features, opens the pull request to main, then after your merge tags, cleans up and merges main into staging.
- After the merge, the agent comments on the delivered Jira tickets, moves them to the project's status after a release and assigns them to its PO, with a Jira account of the extension.
