<procedure name="Production release (MEP)">
Shared branches (feature/*, staging, main) are only entered by merge or by a "Merge commit" pull request. Never rebase, squash, cherry-pick or force-push them, and nothing ever comes down from staging into a feature or a release. A pull request to main or staging is merged by the user, never by you.

1. Tickets
   - Run `git status`: if the working copy has uncommitted changes, tell the user and wait before switching branches.
   - `git fetch origin --prune`.
   - Search Jira with the `jira_search` tool: `{jql}`
   - For each ticket, check that `origin/feature/<ticket>` exists, and whether it is already entirely in staging: `git merge-base --is-ancestor origin/feature/<ticket> origin/staging`. A feature with commits that are not in staging was not tested in recette as it is.
   - A ticket withdrawn from recette keeps its commits in staging after the revert: `git log --oneline --first-parent origin/staging | grep -i "<ticket>"`, and when the most recent of these lines is the merge of `revert/<ticket>`, the ticket is not in recette any more.
   - Show the user one line per ticket: key, title, branch found or not, in staging or not, withdrawn or not. Wait for their go; they may drop tickets. Never go on without it.

2. Release
   - Name it after the current local time: `release/$(date +%Y%m%d_%H%M)`.
   - `git switch -c release/<date> origin/main`
   - For each kept ticket: `git merge --no-ff origin/feature/<ticket>`
   - Conflicts between features are resolved here, in the release's merge commit. Show each conflict to the user and agree on the resolution before committing it.
   - `git push -u origin release/<date>`

3. Pull request to main
   - Open it with Squadron's `create_pull` tool: source `release/<date>`, target `main`, title `MEP du <DD/MM HH:mm> - <ticket keys>`, description listing each ticket with its title.
   - Merging it deploys production. Tell the user to merge it with the "Merge commit" strategy, then wait with `wait_pull` (until `merged`) and end your turn.
   - If it is closed without merge, stop and ask the user.

4. Jira, right after the merge
   - Call the `mep_update_tickets` tool once, with the delivered ticket keys and the comment `Mis en production le <DD/MM/YYYY> à <HH:mm> (release/<date>).` It adds the comment to each ticket, then, as set in the MEP panel for this project, moves it to the status that follows a release and assigns it to the project's PO.
   - Show the user its result. A line with FAILED is for the user to fix in Jira: do not call the tool again, it would comment twice. If the tool is missing or has no Jira account, tell the user and go on.

5. Tag and cleanup, the same day
   ```
   git fetch origin
   git switch main
   git pull
   git branch -d release/<date>
   git push origin --delete release/<date>
   git tag -a release/<date> -m "MEP du <DD/MM HH:mm> : <ticket keys>"
   git push origin release/<date>
   git push origin --delete feature/<ticket> ...
   ```
   The release branch is deleted before the tag, so that a branch and a tag never share a name. Only delete the features that went out.
   - Open the pull request `main` → `staging` with `create_pull`, and tell the user to merge it with "Merge commit". If it has conflicts: `git switch -c post-mep/<date> origin/staging`, `git merge origin/main`, resolve with the user, push, and open `post-mep/<date>` → `staging` instead.
   - Give the user the links of the pull requests, the tag, the list of delivered tickets and what the Jira update did.
</procedure>
