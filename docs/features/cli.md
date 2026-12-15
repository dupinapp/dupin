# Command line

The `dupin` binary inside Dupin.app is also its command-line client. The Homebrew casks, the Nix package and the home-manager module put it on `PATH`. For a direct download, link it yourself, for example `ln -s /Applications/Dupin.app/Contents/MacOS/dupin ~/.local/bin/dupin`.

It lets tools outside Dupin drive it: a terminal, shell script or AI agent can open the panel, prompt you to pick a value, read snapshots or change the configuration. [Extensions](./extensions.md) are different: they run inside Dupin, sandboxed, and respond to a keyword in the panel.

<WaysIn>

Three ways in: you use the panel; extensions run inside Dupin, sandboxed; scripts and agents drive Dupin from outside with `dupin` and `dupin mcp`.

</WaysIn>

## The panel

With a resident Dupin instance, `dupin open --query 'Safari'` shows the panel without activating a result; Enter is ignored for half a second after the panel appears, so a keystroke meant for another app can't accidentally trigger a result.

`printf 'red\nblue\n' | dupin pick` opens a transient picker; Enter prints the original value and Esc exits unsuccessfully. For structured values, use `dupin pick --input-json` with a JSON array. Values are displayed as data, including objects containing paths or action names. Picker sessions never add history entries.

`dupin snapshots list --json` prints saved Snapshot metadata, `dupin snapshots open [--id ID]` shows Settings on the Snapshots page, and `dupin snapshots close` closes Settings if it shows that page; see [Snapshots](./snapshots.md#snapshots).

## Configuration

`dupin config get --json` returns the current configuration. Save a copy as `base.json`, edit a second copy, then run `dupin config set base.json desired.json --json`. The base enables conflict detection against external edits. Changes use the settings service, including managed/read-only files and native shortcut validation; a successful reply follows reconciliation. `--json` emits JSON values on success and an `error` object on failure.

`dupin telemetry status`, `dupin telemetry enable` and `dupin telemetry disable` show and change whether the running Dupin sends the [anonymous usage ping](./telemetry.md#opting-out).

`dupin --help`, `dupin --version` and `dupin --licenses` (the third-party notices bundled with Dupin.app) perform no app or configuration work.

`dupin mcp` serves the same controls, with configuration reading and validation, to agents over the Model Context Protocol; see [MCP server](./mcp.md).

## Headless

These need no resident instance:

```sh
printf '%s' '{"kind":"text","title":"Hello","subtitle":"Headless fixture"}' > /tmp/dupin-view.json
dupin render /tmp/dupin-view.json /tmp/dupin-view.png --json
dupin ext check examples/extensions/word-count-js --json
dupin ext run examples/extensions/word-count-js --query 'two words' --json
```

`dupin ext check DIR` and `dupin ext run DIR --query QUERY` load an extension folder as the launcher does and print its answer; a failure exits non-zero with a diagnostic naming the code, file, field and a fix. `dupin ext test DIR` replays the folder's fixtures, and `dupin ext render DIR FIXTURE OUTPUT.png` renders a fixture's panel (see [Testing and rendering](./extensions.md#testing-and-rendering)). They test a folder on its own; the launcher loads [extensions](./extensions.md) from the configuration folder. Headless rendering shows the given text/detail/pair view without executing actions or loading configuration, history or application providers.

## The control socket

Local control uses length-prefixed JSON, one correlated request/reply per connection, a 512 KiB frame cap, at most eight live connections and a five-minute request deadline. The socket lives in an owner-only Dupin directory under `XDG_RUNTIME_DIR` (or the system per-user temporary directory on macOS, independent of shell `TMPDIR`). A live instance is never replaced; an owner-only socket with no listener is recovered on restart. Picker and settings contention return Busy. Disconnecting cancels a pending picker.

## Reference

Every command is `dupin <command>`; `dupin` alone starts the resident launcher, and Rune's own tooling flags keep working. Options may come in any order, and an option a command doesn't take fails with `invalid arguments; use dupin --help`. Every command except `dupin mcp` takes `--json`.

### Commands that need a running Dupin

They talk to the resident instance over the control socket, and fail with `Dupin is not running` when there is none.

| Command                                                     | Does                                                                                                                                            |
| ----------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `dupin open [--query QUERY]`                                | Shows the panel, with `QUERY` typed if given. Prints nothing; with `--json` it prints `null`.                                                   |
| `dupin pick [--input-json]`                                 | Reads choices from stdin, one per line or, with `--input-json`, a JSON array. Prints the one you choose; <kbd>Esc</kbd> fails with `Cancelled`. |
| `dupin snapshots list`                                      | Lists saved [snapshots](./snapshots.md#snapshots).                                                                                              |
| `dupin snapshots open [--id ID]`                            | Shows Settings on the Snapshots page, at `ID` if given.                                                                                         |
| `dupin snapshots close`                                     | Closes Settings if it shows the Snapshots page.                                                                                                 |
| `dupin config get`                                          | Prints the active configuration as JSON.                                                                                                        |
| `dupin config set BASE.json DESIRED.json`                   | Saves `DESIRED.json`; `BASE.json` is the copy it was edited from, so an external edit since is detected.                                        |
| `dupin telemetry [status \| enable \| disable]`             | Shows, or changes, whether Dupin sends the [usage ping](./telemetry.md#opting-out). `status` is the default.                                    |
| `dupin sync status \| now \| off`                           | Shows [sync](./sync.md), syncs at once, or stops syncing on this Mac.                                                                           |
| `dupin sync on \| join [--folder DIR] [--passphrase-stdin]` | Starts a vault, or joins another Mac's. A relative `DIR` is taken from the current folder.                                                      |
| `dupin sync remove-device ID`                               | Removes a Mac from the vault. `ID` is the 32-character device ID `dupin sync status` shows.                                                     |

`dupin sync on --passphrase-stdin` and `dupin sync join --passphrase-stdin` read the passphrase from the first line of stdin, up to 1,024 bytes. `dupin sync join` in a terminal asks for it instead, without echoing it; an empty answer uses iCloud Keychain.

`dupin open`, `dupin snapshots open` and `dupin pick` fail with `Busy: picker active` while a picker is open, and `dupin config set` fails with `Busy: settings save pending` while an earlier settings save is still pending.

### Commands that need no running Dupin

| Command                                                                  | Does                                                                                         |
| ------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- |
| `dupin render VIEW.json OUTPUT.png`                                      | Renders a text, detail or pair view to a PNG, headless. It gives up after 30 seconds.        |
| `dupin ext new DIR [--ts \| --bundle]`                                   | Creates a package; see [Creating a package](./extension-testing.md#creating-a-package).      |
| `dupin ext dev DIR [--sourcemap]`                                        | Keeps a development copy in the extensions folder until you stop it.                         |
| `dupin ext build DIR [--sourcemap]`                                      | Bundles a package; see [Building a bundle](./extension-distribution.md#building-a-bundle).   |
| `dupin ext types DIR [--check]`                                          | Replaces the package's `dupin.d.ts` with this Dupin's; `--check` only fails when it differs. |
| `dupin ext check DIR`                                                    | Loads and compiles the package and says what it exports.                                     |
| `dupin ext run DIR --query QUERY`                                        | Answers one query as the launcher would.                                                     |
| `dupin ext test DIR [--update]`                                          | Replays the package's fixtures; `--update` rewrites what they expect.                        |
| `dupin ext render DIR FIXTURE.json OUTPUT.png [--step N] [--record DIR]` | Renders the panel after step `N` of a fixture, counting from 1.                              |
| `dupin ext revision DIR`                                                 | Prints the package's revision, the hash its grants belong to.                                |
| `dupin ext search [QUERY]`                                               | Lists public GitHub repositories tagged `dupin-extension`.                                   |
| `dupin ext install github:OWNER/REPO[@REF] \| URL[@REF] \| DIR`          | Installs a package; see [Installing and updating](./extensions.md#installing-and-updating).  |
| `dupin ext list`                                                         | Lists what `dupin ext install` placed, with each package's state and grants.                 |
| `dupin ext update [NAME]`                                                | Updates one installed package, or all of them.                                               |
| `dupin ext sync`                                                         | Restores the installed packages the list names but the extensions folder lacks.              |
| `dupin ext remove NAME`                                                  | Removes an installed package, its grants and its stored data.                                |
| `dupin ext eject NAME`                                                   | Copies a bundled extension into the extensions folder to edit.                               |
| `dupin ext --help`                                                       | Lists the `dupin ext` commands.                                                              |
| `dupin mcp [--workspace DIR]`                                            | Serves [MCP](./mcp.md) on stdio. Its panel tools need a running Dupin.                       |
| `dupin --help`, `--version`, `--licenses`                                | Print the command list, the version and the third-party notices.                             |

`dupin ext install`, `list`, `update`, `sync` and `remove` change the installed list that [encrypted storage](./storage.md) holds. With Dupin running they ask it to make the change; without, they open the list themselves.

### Output and exit status

A command that succeeds exits 0 and one that fails exits 1. Without `--json`, a failure prints `dupin: <message>` on stderr, followed by `hint: <fix>` for an extension diagnostic. With `--json`, a failure prints `{"error": "<message>"}` on stdout, and an extension diagnostic adds a `diagnostic` object naming its code, file, field and fix. `dupin ext test` prints its report either way and exits 1 when a step fails.

With `--json`, a command prints one JSON value, except `dupin ext dev`, which prints one line each time it publishes or fails to.

| Command                      | `--json` prints                                                                                                                               |
| ---------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `--help`                     | `{"help"}`                                                                                                                                    |
| `--version`                  | `{"version"}`                                                                                                                                 |
| `--licenses`                 | `{"path", "notices"}`                                                                                                                         |
| `render`, `ext render`       | `{"png"}`; `ext render` adds `step`, `width`, `height`, `scale` and `shown`                                                                   |
| `config get`                 | The configuration                                                                                                                             |
| `telemetry`                  | `{"setting"}`, with `off` naming why when telemetry is off                                                                                    |
| `sync`                       | The sync status                                                                                                                               |
| `ext new`                    | `{"created"}`, the files written                                                                                                              |
| `ext build`                  | `{"name", "output", "rolldown", "sourcemap"}`                                                                                                 |
| `ext types`                  | `{"file", "apiVersion", "updated"}`                                                                                                           |
| `ext check`                  | `{"id", "name", "version", "keyword", "exports", "defaultSearch", "shaders", "typesOutdated"}`                                                |
| `ext revision`               | `{"package", "revision", "scopes"}`                                                                                                           |
| `ext run`                    | `{"kind": "results", "items"}`, each item with its `id`, `view`, `actions` and any `detail`                                                   |
| `ext dev`                    | `{"published", "revision", "path"}` or `{"error", "diagnostic"}`                                                                              |
| `ext search`                 | `{"reviewed", "topic", "total", "incomplete", "repositories"}`                                                                                |
| `ext install`                | The installed package: `name`, `version`, `keyword`, `source`, `ref`, `commit`, `content_hash`, `changed`, `requested`, `added` and `removed` |
| `ext list`, `update`, `sync` | `{"packages"}`, each as `install` prints it; `list` adds `state`, `problem`, `installed_at` and `granted`                                     |
| `ext remove`                 | `{"removed"}`                                                                                                                                 |
| `ext eject`                  | `{"name", "path", "extensions"}`                                                                                                              |

### Limits

| Input                       | Limit                                      |
| --------------------------- | ------------------------------------------ |
| `config set`'s two files    | 64 KiB each                                |
| `pick`'s stdin              | 256 KiB                                    |
| `snapshots open --id`       | 1 to 128 characters, not starting with `-` |
| `sync remove-device`'s `ID` | Exactly 32 characters                      |
| `--passphrase-stdin`        | 1,024 bytes                                |
| `--step`                    | A whole number from 1                      |

Arguments must be UTF-8.
