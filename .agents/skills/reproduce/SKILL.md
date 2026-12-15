---
name: reproduce
description: Reproduces a reported Dupin bug before naming its cause or fixing it, and cuts it down to a minimal case. Use whenever a bug or error is reported, whether asked to fix it, file it, or only explain why it happened.
---

# Reproducing a bug

A diagnosis, or a test written from it, only shows the theory is self-consistent. Reproduce the symptom as it was reported, in the real app, before naming a cause. A reproduction is the problem and nothing else: https://antfu.me/posts/why-reproductions-are-required.

- Pick the cheapest run that still shows the symptom: a headless scenario in `scripts/headless/` ([Headless renders](../../../docs/development.md#headless-renders)) for what the panel draws or answers; an E2E scenario ([e2e](../e2e/SKILL.md)) or the real app on a [Testbox](../../../docs/development.md#remote-development-with-testbox) for what headless cannot reach, such as Liquid Glass, permissions, the IME, the hotkey or another app coming to the front. Keep the screenshots or recording that show it; that is your `before`.
- The app reads whatever the Mac it runs on holds (files, calendars, contacts, reminders, the clipboard), and recording mode only swaps some of it for fixtures. Run anything that reads that data on a Testbox or a disposable Mac, never the user's, and keep the user's data out of what you post. Rebuild a reported input with only the fields the failure needs and synthetic values for the rest.
- Cut it down to the smallest setup that still fails (one scenario, one query, one extension fixture), changing one thing at a time, and check it fails the same way (same rows, frame, error or state).
- After a fix, run both the minimal and the original reproduction on your branch; say the symptom is gone only if the original says so.
- Keep throwaway harnesses under `target/` and out of the commit. Put the reproduction's steps and output in the pull request or the issue ([create-issue](../create-issue/SKILL.md)).
- If it does not reproduce, say what you tried and call the cause a hypothesis; [create-pr](../create-pr/SKILL.md) says when a fix may still be opened. If part of the real setup cannot run (a permission the box lacks, a third-party service you must not call), say which part and why.
