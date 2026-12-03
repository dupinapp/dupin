---
name: e2e
description: Writes and runs Dupin's native E2E scenarios in scripts/e2e/. Use when a change, a fix or a bug reproduction needs E2E coverage, or when asked to run E2E.
---

# E2E

E2E drives the real app bundle with agent-desktop and is the evidence that counts ([Verifying before a pull request](../../../docs/development.md#verifying-before-a-pull-request)).

- A scenario is a `<feature>-stage` in `scripts/e2e/<feature>.nu`, built from the helpers in `scripts/e2e/driver.nu` (`press`, `type-text`, `poll`, `wait-for-log`, `evidence`). Extend the stage that covers the feature; add a new one only for a new feature, and register it in `main run` of `scripts/e2e.nu` and in its closing `print`.
- Assert what the user would see: rows, focus, frames, or a `dupin-trace:` line in the log. Fail with `error make` naming what was expected and what was seen. Take `evidence` at the moments a reviewer needs to see.
- Data comes from fixtures (`scripts/e2e/fixtures/`, the `*-fixture.nu` helpers), never from the Mac's own calendars, contacts, reminders or files.
- Run it with `just e2e <Dupin.app> [--record]` on a Testbox ([verify-on-testbox](../verify-on-testbox/SKILL.md)) or in CI, never on a Mac in use. Output, screenshots, the log and the recording land in `target/e2e/`.
