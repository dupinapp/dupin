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

Run `dupin` on its own to start the launcher. For a command, use the argument order shown below. Append `--json` for machine-readable output, except with `dupin mcp`, which uses its own protocol.

### Commands that need a running Dupin

They talk to the resident instance over the control socket, and fail with `Dupin is not running` when there is none.

| Command                                                     | Does                                                                                                                                            |
| ----------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `dupin open [--query QUERY]`                                | Shows the panel, with `QUERY` typed if given. Prints nothing. With `--json` it prints `null`.                                                   |
| `dupin pick [--input-json]`                                 | Reads choices from stdin, one per line or, with `--input-json`, a JSON array. Prints the one you choose. <kbd>Esc</kbd> fails with `Cancelled`. |
| `dupin snapshots list`                                      | Lists saved [snapshots](./snapshots.md#snapshots).                                                                                              |
| `dupin snapshots open [--id ID]`                            | Shows Settings on the Snapshots page, at `ID` if given.                                                                                         |
| `dupin snapshots close`                                     | Closes Settings if it shows the Snapshots page.                                                                                                 |
| `dupin config get`                                          | Prints the active configuration as JSON.                                                                                                        |
| `dupin config set BASE.json DESIRED.json`                   | Applies edits from `DESIRED.json` using the original `BASE.json` to detect conflicting changes.                                                 |
| `dupin ext trace start NAME \| show \| stop`                | Traces one package's [permission checks](./extension-permissions.md#inspecting-permission-checks) in memory.                                    |
| `dupin telemetry [status \| enable \| disable]`             | Shows or changes whether Dupin sends the [usage ping](./telemetry.md#opting-out). `status` is the default.                                      |
| `dupin sync status \| now \| off`                           | Shows [sync](./sync.md), syncs at once, or stops syncing on this Mac.                                                                           |
| `dupin sync on \| join [--folder DIR] [--passphrase-stdin]` | Starts a vault, or joins another Mac's. A relative `DIR` is taken from the current folder.                                                      |
| `dupin sync remove-device ID`                               | Removes a Mac from the vault. `ID` is the device ID `dupin sync status` shows.                                                                  |

When `dupin sync on` generates a recovery passphrase, it prints it once. The `--json` output includes it in the `passphrase` field. Save it somewhere secure and keep the output out of logs.

To supply your own passphrase, use `dupin sync on --passphrase-stdin`. Both `on` and `join` read the first line of stdin with this flag. In a terminal, `dupin sync join` without the flag prompts without echoing your response. Press <kbd>Return</kbd> at the empty prompt to use iCloud Keychain.

`dupin open`, `dupin snapshots open` and `dupin pick` fail with `Busy: picker active` while a picker is open, and `dupin config set` fails with `Busy: settings save pending` while an earlier settings save is still pending.

### Commands that need no running Dupin

| Command                                                                  | Does                                                                                                                                                                                                                               |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `dupin render VIEW.json OUTPUT.png`                                      | Renders a text, detail or pair view to a PNG. With `--json` the render runs in a separate process with a 30-second deadline.                                                                                                       |
| `dupin ext new DIR [--ts \| --bundle \| --template NAME]`                | Creates a package. `NAME` is `keyword`, `catalogue` or `action`. See [Creating a package](./extension-testing.md#creating-a-package).                                                                                              |
| `dupin ext dev DIR [--sourcemap]`                                        | Publishes a development copy and watches for changes. The last published revision stays installed when you stop the command.                                                                                                       |
| `dupin ext build DIR [--sourcemap]`                                      | Bundles a package. See [Building a bundle](./extension-distribution.md#building-a-bundle).                                                                                                                                         |
| `dupin ext types DIR [--check]`                                          | Updates the package’s `dupin.d.ts`. `--check` leaves it alone and fails if it is missing or out of date.                                                                                                                           |
| `dupin ext check DIR`                                                    | While writing a package: says what it exports, or what is wrong and where. See [Checking and running](./extension-testing.md#checking-and-running).                                                                                |
| `dupin ext doctor DIR`                                                   | Before sharing or reviewing a package: lists the permissions and macOS access it needs, and fails if its `dupin.d.ts` differs from this Dupin's.                                                                                   |
| `dupin ext run DIR --query QUERY`                                        | Answers one query as the launcher would.                                                                                                                                                                                           |
| `dupin ext test DIR [--update]`                                          | Replays the package's fixtures. `--update` rewrites what they expect.                                                                                                                                                              |
| `dupin ext bench DIR [--iterations N]`                                   | Times the fixture replays. See [Benchmarking](./extension-testing.md#benchmarking).                                                                                                                                                |
| `dupin ext render DIR FIXTURE.json OUTPUT.png [--step N] [--record DIR]` | Renders the panel after step `N` of a fixture, counting from 1.                                                                                                                                                                    |
| `dupin ext revision DIR`                                                 | Prints the package's revision, the hash its grants belong to.                                                                                                                                                                      |
| `dupin ext search [QUERY]`                                               | Lists public GitHub repositories tagged `dupin-extension`.                                                                                                                                                                         |
| `dupin ext install github:OWNER/REPO[@REF] \| URL[@REF] \| DIR`          | Installs a package. See [Installing and updating](./extensions.md#installing-and-updating). `--expect-name NAME --expect-content-hash HASH` [installs only that package](./extension-distribution.md#installing-an-exact-package). |
| `dupin ext list`                                                         | Lists what `dupin ext install` placed, with each package's state and grants.                                                                                                                                                       |
| `dupin ext update NAME --dry-run`                                        | [Preview declared permission changes](./extension-distribution.md#previewing-an-update) without installing.                                                                                                                        |
| `dupin ext update [NAME]`                                                | Updates one installed package, or all of them.                                                                                                                                                                                     |
| `dupin ext sync`                                                         | Restores the installed packages the list names but the extensions folder lacks.                                                                                                                                                    |
| `dupin ext remove NAME`                                                  | Removes an installed package, its grants and its stored data.                                                                                                                                                                      |
| `dupin ext eject NAME`                                                   | Copies a bundled extension into the extensions folder to edit.                                                                                                                                                                     |
| `dupin ext --help`                                                       | Lists the `dupin ext` commands.                                                                                                                                                                                                    |
| `dupin mcp [--workspace DIR]`                                            | Serves [MCP](./mcp.md) on stdio. Its panel tools need a running Dupin.                                                                                                                                                             |
| `dupin --help`, `--version`, `--licenses`                                | Print the command list, the version and the third-party notices.                                                                                                                                                                   |

`dupin ext install`, `list`, `update`, `sync` and `remove` read or change the installed package list in [encrypted storage](./storage.md). When the launcher holds the list open, the commands ask it to read or save the list.

### Output and exit status

A successful command exits with status 0. A failed command exits with status 1 and prints `dupin: <message>` on stderr. An extension diagnostic can include a `hint: <fix>` line. With `--json`, the error goes to stdout as an object with an `error` field and, for an extension diagnostic, a `diagnostic` field. `dupin ext test` prints a report even when a step fails and the command exits with status 1, and `dupin ext doctor` does the same when `dupin.d.ts` differs.

With `--json`, each command prints one JSON value. `dupin ext dev` prints one line per publication or failed attempt. The table lists the fields or value to expect on success.

| Command                                     | JSON output                                                                                                                                                                                                                                      |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `--help`, `ext --help`                      | `help`                                                                                                                                                                                                                                           |
| `--version`                                 | `version`                                                                                                                                                                                                                                        |
| `--licenses`                                | `path`, `notices`                                                                                                                                                                                                                                |
| `open`, `snapshots open`, `snapshots close` | `null`                                                                                                                                                                                                                                           |
| `pick`                                      | The selected value                                                                                                                                                                                                                               |
| `snapshots list`                            | `entries`, `truncated`, `problem`                                                                                                                                                                                                                |
| `config get`, `config set`                  | The active configuration                                                                                                                                                                                                                         |
| `render`                                    | `png`                                                                                                                                                                                                                                            |
| `ext trace`                                 | `active`, the traced `package` while active, and `events` with `unix_ms`, `capability`, `decision` and a denial's `code`                                                                                                                         |
| `telemetry`                                 | `setting`, `sending`, `off`, `docs`. Check `sending` to see whether Dupin can send. If it cannot, `off` gives the reason.                                                                                                                        |
| `sync`                                      | Sync status. `sync on` also returns the secret `passphrase` when it generates one.                                                                                                                                                               |
| `ext new`                                   | `created`, the files written                                                                                                                                                                                                                     |
| `ext build`                                 | `name`, `output`, `rolldown`, `sourcemap`                                                                                                                                                                                                        |
| `ext types`                                 | `file`, `apiVersion`, `updated`                                                                                                                                                                                                                  |
| `ext check`                                 | `id`, `name`, `version`, `keyword`, `exports`, `shaders`. Packages with code also include `defaultSearch` and `typesOutdated`.                                                                                                                   |
| `ext doctor`                                | `passed`, `apiVersion`, `declarations`, `permissions` (each with `scope`, `macOS`, `needsSelection` and, by type, `methods`, `access`, `output`, `background`, `sshAgent`, `fields`, `pastDays`, `futureDays` and `completedDays`), `shaderPack` |
| `ext revision`                              | `package`, `revision`, `scopes`                                                                                                                                                                                                                  |
| `ext run`                                   | `kind` set to `results` and `items` with `id`, `view`, `actions` and, where present, `section`, `icon` or `image`, and `detail`                                                                                                                  |
| `ext test`                                  | The fixture report                                                                                                                                                                                                                               |
| `ext bench`                                 | `passed`, `iterations`, and `fixtures`, each with `fixture`, `runs`, `total` and `steps`                                                                                                                                                         |
| `ext render`                                | `png`, `step`, `width`, `height`, `scale`, `shown`                                                                                                                                                                                               |
| `ext dev`                                   | `published`, `revision`, `path` on success or `error`, `diagnostic` on failure                                                                                                                                                                   |
| `ext search`                                | `reviewed`, `topic`, `total`, `incomplete`, `repositories`                                                                                                                                                                                       |
| `ext install`                               | `name`, `version`, `keyword`, `source`, `ref`, `commit`, `content_hash`, `requested`, `changed`, `added`, `removed`                                                                                                                              |
| `ext update NAME --dry-run`                 | `name`, `version`, `ref`, `commit`, `content_hash`, `changed`, `source_changed` and arrays of scope keys in `added`, `removed`, `widened`, `narrowed` and `replaced`                                                                             |
| `ext update`, `ext sync`                    | `packages`, an array of results with the same fields as `ext install`                                                                                                                                                                            |
| `ext list`                                  | `packages`, each with `name`, `version`, `keyword`, `source`, `ref`, `commit`, `content_hash`, `requested`, `state`, `problem`, `installed_at`, `granted`                                                                                        |
| `ext remove`                                | `removed`                                                                                                                                                                                                                                        |
| `ext eject`                                 | `name`, `path`, `extensions`                                                                                                                                                                                                                     |

`declarations` in `ext doctor` is one of these values:

| Value            | `dupin.d.ts`                                                |
| ---------------- | ----------------------------------------------------------- |
| `current`        | Matches this Dupin's.                                       |
| `missing`        | Is absent.                                                  |
| `outdated`       | Describes an older `apiVersion`.                            |
| `newer`          | Describes a newer `apiVersion`.                             |
| `edited`         | Differs from this Dupin's, with the same `apiVersion`.      |
| `unversioned`    | Differs from this Dupin's and declares no `apiVersion`.     |
| `not-applicable` | Is not compared, because the package is only a shader pack. |

### Limits

Arguments must be UTF-8.

| Input                   | Limit                                         |
| ----------------------- | --------------------------------------------- |
| `open --query`          | 4,096 bytes                                   |
| `config set` files      | 64 KiB each                                   |
| `pick` stdin            | 256 KiB and 1 to 1,000 values                 |
| `snapshots open --id`   | 1 to 128 bytes. The ID cannot start with `-`. |
| `sync remove-device` ID | 32 lower-case hexadecimal digits              |
| `--passphrase-stdin`    | 1,024 bytes excluding the line ending         |
| `ext render --step`     | A whole number from 1                         |
