## 0.1.0 · 2026-11-27

- First version: for each project, its Jira key and the status that means ready for production.
- Prepare the release opens an agent that lists your tickets in that status, checks their features went through staging, and waits for your go.
- The agent creates the release from main, merges the features, opens the pull request to main, then after your merge tags, cleans up and merges main into staging.
- After the merge, the agent comments on the delivered Jira tickets, moves them to the project's status after a release and assigns them to its PO, with a Jira account of the extension.
