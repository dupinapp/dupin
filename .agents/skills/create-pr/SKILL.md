---
name: create-pr
description: Writes and opens a pull request on dupinapp/dupin. Use before opening any pull request, whether the user asks for one or the task calls for it.
---

# Create PR

A pull request is one reviewable responsibility; split independent work. The title format, Testbox check and attribution note are in [AGENTS.md](../../../AGENTS.md) and [Commits and pull requests](../../../docs/development.md#commits-and-pull-requests).

- Title: the change the user sees and why it matters, not the mechanism. The title becomes the commit on `main`.
  - ❌ `fix(settings): skip removing tables in document::apply`
  - ✅ `fix(settings): stop saves dropping unknown keys from tables they clear`
- Body: fill `.github/PULL_REQUEST_TEMPLATE.md` in proportion to the change. Open with the problem as the user met it, then the root cause and why this fix; never lead with a list of edits. List only checks that actually ran.
- Open it ready for review, not as a draft, and pass the body with `--body-file -`.
