# T3 Code Threads

Type `t3` and Space to search one project's thread titles. Search for `waiting` to find threads marked **Needs input** when the CLI reports `waitingForInput`. Return copies a validated thread link or, if unavailable, the thread ID.

## Set up a local copy

1. In Dupin Settings → Extensions, choose T3 Code Threads. Enter the project ID or absolute checkout path and press Return. Clear the field and press Return to stop listing threads.
2. Choose the installed `t3` executable for **threads** when Dupin asks, and start T3 Code. The CLI must support `t3 thread list --project <id-or-path> --json`, as T3 Code 0.1.18 does. Dupin runs it with a fixed `PATH` of `/usr/bin:/bin:/usr/sbin:/sbin`.
3. To show **Open on app.t3.codes**, set **Hosted links** to `on` in Settings → Extensions and press Return. Return then sends the environment and thread IDs to that site, which may require sign-in. Command-K still offers copying. Any other value hides the browser action.

The extension reads the CLI's thread summaries with its existing connection. It does not access files, messages, credentials or databases. No query text goes into the command. The catalogue refreshes after 60 seconds and indexes up to 500 distinct supported IDs and 128 characters per title. Output over 1 MiB is rejected.

Only matching v2 thread links and HTTPS thread links on app.t3.codes are accepted. IDs use ASCII letters, digits, underscores and hyphens, or T3 Code's `mcp:<uuid>` and `mcp:launch:<64-hex>` forms. For unsupported or mismatched links only copying the ID is available.

Run `dupin ext check examples/extensions/t3` and `dupin ext test examples/extensions/t3`. Fixtures supply settings and CLI output, and record actions without opening a browser.
