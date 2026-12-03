---
name: create-issue
description: Writes and files a GitHub issue on dupinapp/dupin. Use before opening any issue, whether the user asks for one or the task calls for it.
---

# Create Issue

An issue states one problem so that a maintainer can act on it without asking back. Keep it short, concrete, and in plain words; cut whatever does not help someone reproduce, decide, or fix.

## Workflow

1. Search open and closed issues and pull requests for the same problem (`gh search issues --include-prs --repo dupinapp/dupin "<symptom>"`). If one exists, give the user its URL and a draft of what is new instead of filing another; post on it only when they say so.
2. For a feature, check it against [docs/philosophy.md](../../../docs/philosophy.md) first. If it conflicts, tell the user how and propose a version that fits; don't file the conflicting one.
3. Pick the form in `.github/ISSUE_TEMPLATE/`: `bug_report.yml` or `feature_request.yml`. `gh issue create` cannot fill a YAML form, so write the body with each field's `label` as a `###` heading in the form's order, use the form's `title` prefix and `labels`, and fill every required field.
4. Title: the problem as the user meets it, not the fix you guess at.
   - ❌ `bug: clamp the panel height in layout`
   - ✅ `bug: the panel grows past the bottom of the screen with many results`
5. Body:
   - Bug: what happened, what was expected, and the fewest steps from a fresh launch that reproduce it. Reproduce it first with the [reproduce](../reproduce/SKILL.md) skill; if it does not reproduce, say so and what was tried. Give the Dupin version (or the commit for a source build) and the macOS version (`sw_vers -productVersion`).
   - Feature: the task the user cannot do well today, then the behavior wanted, described from the keyboard.
   - Put a suspected cause under Additional context as a hypothesis, naming the file and commit read; say whether it was confirmed.
   - Claim only what was observed. Attach real logs, screenshots or recordings; never invent them.
6. Start the body with the attribution note from [AGENTS.md](../../../AGENTS.md), worded `opened this`.
7. Filing is public. File it when the user asked for an issue; otherwise show the draft first. Remove personal information (home paths, user names, calendar or contact data) from the body and attachments.
8. Pass the body with `--body-file -`, then re-read it with `gh issue view` and report the URL.
