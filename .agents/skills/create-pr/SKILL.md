---
name: create-pr
description: Writes and opens a pull request on dupinapp/dupin. Use before opening any pull request, whether the user asks for one or the task calls for it.
---

# Create PR

A pull request is one reviewable responsibility; split independent work. The title format is in [Commits and pull requests](../../../docs/development.md#commits-and-pull-requests), and the attribution note in [AGENTS.md](../../../AGENTS.md).

- Before opening one that could change the app, verify the change on a Testbox and put a video of it in the body, with the [verify-on-testbox](../verify-on-testbox/SKILL.md) skill. Don't open it without that.
- A fix needs the bug reproduced first with the [reproduce](../reproduce/SKILL.md) skill: show it failing before the fix and passing after. If it did not reproduce, don't open the fix unless the user says to open it anyway, knowing that.
- Title: the change the user sees and why it matters, not the mechanism. The title becomes the commit on `main`.
  - ❌ `fix(settings): skip removing tables in document::apply`
  - ✅ `fix(settings): stop saves dropping unknown keys from tables they clear`
- Body: fill `.github/PULL_REQUEST_TEMPLATE.md` in proportion to the change. Open with the problem as the user met it, then the root cause and why this fix; never lead with a list of edits. List only checks that actually ran.
- Screenshots and recordings: reference local files with Markdown (`![alt](./shot.png)`, not `<img src>`) and upload them with `gh pr create --attach` or `gh pr edit --attach`; never commit them, and never invent media.
- Open it ready for review, not as a draft, and pass the body with `--body-file -`.
