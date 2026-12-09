## 0.4.1 · 2026-12-09

- The Production release panel follows the language you chose in Squadron (Settings › Preferences), from Squadron 0.86. Before, it keeps your system's language.

## 0.4.0 · 2026-12-09

- The Production release panel is redone on one sheet: the fields on the left, the deployment specifics on the right, and Prepare the release always in view at the bottom (Ctrl ↵).
- The tickets of the release are listed in the panel, with their title and a link to Jira. Add a ticket outside the query by its key, or remove one you added: the agent gets them with the others.
- When several people match the product owner, one button per person picks the right one.
- A table shows what the agent will do with this setup, updated as you type, and the save state shows next to the button (Ctrl S saves, Esc undoes a field).
- Add your Jira or Bitbucket account from the panel: the button opens its form in Settings.
- The panel and its messages follow your language; what the agent receives is in English.
- Needs Squadron 0.73.0 or later.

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
