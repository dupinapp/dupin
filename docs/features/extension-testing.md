# Developing and testing extensions

`dupin ext` scaffolds a package, keeps a development copy live in the launcher, and checks, runs, tests and renders a package without the launcher, using the same sandboxed extension host the launcher uses.

```sh
dupin ext new greeter --ts                 # scaffold a package
dupin ext dev greeter                      # keep a live copy in the extensions folder
dupin ext check greeter                    # load and compile it
dupin ext run greeter --query 'Dupin'      # answer one query
dupin ext test greeter                     # replay its fixtures
dupin ext render greeter greeter/fixtures/search.json search.png
```

| Command                                                                                                      | Does                                                                              |
| ------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| [`dupin ext new <dir> [--ts \| --bundle \| --template NAME]`](#creating-a-package)                           | Creates a package in a new or empty folder.                                       |
| [`dupin ext dev <dir> [--sourcemap]`](#developing-live)                                                      | Publishes a development copy to the extensions folder and keeps it current.       |
| [`dupin ext types <dir> [--check] [--json]`](#updating-dupindts)                                             | Replaces the package's `dupin.d.ts` with this Dupin's.                            |
| [`dupin ext check <dir>`](#checking-and-running)                                                             | Loads and compiles the package and says what it exports.                          |
| [`dupin ext doctor <dir> [--json]`](#checking-and-running)                                                   | Checks compatibility and lists required permissions.                              |
| [`dupin ext run <dir> --query Q [--json]`](#checking-and-running)                                            | Answers one query as the launcher would.                                          |
| [`dupin ext test <dir> [--update] [--json]`](#testing-and-rendering)                                         | Replays every fixture and compares each step with its `expect`.                   |
| [`dupin ext bench <dir> [--iterations N] [--json]`](#benchmarking)                                           | Times fixture replays and individual steps.                                       |
| [`dupin ext render <dir> <fixture> <output.png> [--step N] [--record DIR] [--json]`](#testing-and-rendering) | Renders the panel after a fixture's step, and with `--record` records the replay. |
| [`dupin ext build <dir> [--sourcemap]`](./extension-distribution.md#building-a-bundle)                       | Bundles a package with npm dependencies.                                          |

<details>
<summary>Packages and the host</summary>

Every command compiles and runs the package in the same sandboxed extension host the launcher uses, so a package behaves identically and stays just as contained when you or an agent test it. The package's `name` is its ID and the name of its folder in `extensions/`; the [manifest](./extension-manifest.md) is the `dupin` key of its `package.json`.

</details>

## Creating a package

`dupin ext new <dir>` creates a package with a manifest, a `search` function that greets the query, `dupin.d.ts` for editors and a fixture. `dupin ext new .` names it after the current folder.

Use `dupin ext new symbols --template catalogue` to start with an `items` export. Dupin matches symbol names and Enter copies the chosen symbol. The `action` template passes a word count to a named handler that shows a toast. The `keyword` template uses the same greeting search as `--ts`. All three include TypeScript, a matching fixture and no permission requests.

| Flag              | `dupin.main`   | For                                                                                     |
| ----------------- | -------------- | --------------------------------------------------------------------------------------- |
| None              | `src/main.js`  | Plain JavaScript.                                                                       |
| `--ts`            | `src/main.ts`  | TypeScript that Dupin runs as written.                                                  |
| `--bundle`        | `dist/main.js` | A package with npm dependencies, bundled from `src/main.ts`.                            |
| `--template NAME` | `src/main.ts`  | A TypeScript `keyword`, `catalogue` or `action` package. Not with `--ts` or `--bundle`. |

<details>
<summary>The files it writes</summary>

The folder must be new or empty. Its name becomes the ID, so it takes 1–64 lowercase letters, digits or hyphens.

| File                          | Purpose                                                                                                                                                                                 |
| ----------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `package.json`                | The name, version 0.1.0, `"keywords": ["dupin-extension"]` and the `dupin` key, with the ID as the keyword and `sf:puzzlepiece.extension` as the [icon](./extension-manifest.md#icons). |
| `src/main.js`, `src/main.ts`  | The entry module. JavaScript by default, TypeScript with `--ts`, `--template` or `--bundle`.                                                                                            |
| `dupin.d.ts`                  | The API's declarations, for editors and `tsc --noEmit`.                                                                                                                                 |
| `fixtures/search.json`        | A [fixture](#fixtures): a query, the row it answers with and what Enter on it does.                                                                                                     |
| `README.md`                   | How to develop, build and share the package.                                                                                                                                            |
| `jsconfig.json`               | Without a flag. Lets the editor give every JavaScript file in the package the `dupin.d.ts` types, since the guest sees ES2023 and nothing else.                                         |
| `tsconfig.json`, `.gitignore` | `--ts`, `--template` and `--bundle`. The compiler sees ES2023 and nothing else, matching the guest.                                                                                     |
| `rolldown.config.ts`          | `--bundle` only. How `dupin ext build`, `dupin ext dev` and the workflow bundle `src/main.ts`.                                                                                          |
| `.github/workflows/build.yml` | `--bundle` only. Rebuilds `dist/main.js` with Rolldown when a push to `main` changes its sources, and commits it.                                                                       |

</details>

<details>
<summary>The <code>--bundle</code> scaffold</summary>

With `--bundle`, `package.json` adds `"source": "src/main.ts"`, pins `rolldown` to an exact version in `devDependencies`, and `dupin.main` is `dist/main.js`. Dupin ignores `source`; it tells `dupin ext build` what to bundle. Run `bun install` once and commit the `bun.lock` it writes.

The workflow installs exactly what `bun.lock` pins, with `--frozen-lockfile` and without install scripts, and runs Rolldown on Bun with the same `rolldown.config.ts`. It installs and bundles in a job that can only read the repository and keeps no Git credentials; a second job, which runs no dependency code, holds the write token and commits the bundle.

</details>

<details>
<summary><code>dupin.d.ts</code></summary>

`dupin.d.ts` is a copy of [`sdk/dupin.d.ts`](../../sdk/dupin.d.ts) for the version of Dupin that created it; [`dupin ext types`](#updating-dupindts) brings it up to date. Its `apiVersion` matches the one exported by the host's `dupin` module. Everything in `apiVersion` 5 lives in the `dupin` module: `search`, `items(ctx)`, sections, details, accessories and answers, item actions, `views` with their lists, details and forms, `actions` with their effects on pages, `events`, the `filters` and kind actions a package [provides to `advanced`](./advanced.md#extensions), the capabilities and `DupinError`.

</details>

## Updating `dupin.d.ts`

`dupin ext types <dir>` replaces the package's `dupin.d.ts` with the one this Dupin ships, so your editor and `tsc` see the API the launcher currently offers. `dupin.d.ts` is a generated copy; keep your own declarations in separate files. With `--check`, it changes nothing and fails with `types-outdated` unless the file already matches, which is useful in CI.

`dupin ext check` also warns when the package's `dupin.d.ts` differs from this Dupin's (unless it declares a newer `apiVersion`), and `--json` reports this as `typesOutdated`. The API grows between `apiVersion` bumps, so a copy with the same version can still lack newer additions.

## Developing live

`dupin ext dev <dir>` publishes a development copy to the extensions folder and keeps it current. A running Dupin with **Extensions folder** on reloads it after each change. Stop `dev` with ⌃C; the last revision stays installed until you delete `extensions/<name>` and `extensions/.dev/<name>`.

<details>
<summary>How it works</summary>

It polls the package, skipping dotfiles, `node_modules` and the bundle, and after each change it bundles (if the package has `source`), copies `package.json` and the modules into a new revision, and validates it just as `dupin ext check` does. Only a revision that passes goes live: `extensions/<name>` is a symlink to `extensions/.dev/<name>/r<N>`, replaced atomically with a rename so Dupin never sees a half-written copy. A failed build or check prints its diagnostic and leaves the previous revision live. Each revision prints a line to stdout, or with `--json`, one JSON object per line.

`dev` refuses to replace an `extensions/<name>` that is not its own symlink, keeping an installed extension of the same name safe.

</details>

## Checking and running

`check` and `doctor` load and compile a package the same way, but answer different questions.

| Use      | When                          | It tells you                                                                                                  |
| -------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `check`  | While writing the package     | What it exports, and what is wrong, down to the file and field. An outdated `dupin.d.ts` is only a note.      |
| `doctor` | Before you share or review it | Which permissions it asks for and the macOS access they need. A `dupin.d.ts` from another Dupin is a failure. |

```sh
dupin ext check examples/extensions/word-count-js
dupin ext run examples/extensions/word-count-js --query 'two words'
dupin ext doctor examples/extensions/reminders --json
```

`check` compiles the package and says whether it exports `search` or `items`. `run` answers one query as the launcher would; host requests fail as `unavailable`, so use [`dupin ext test`](#testing-and-rendering) to answer them from a fixture. Both exit non-zero on failure.

`doctor` validates the package, manifest and exports, reports this Dupin's SDK API version, and compares any local `dupin.d.ts` with its own. A missing file is fine. One that differs exits non-zero: refresh outdated declarations with `dupin ext types <dir>`, or upgrade Dupin if they are newer. Shader-only packs skip the comparison. Each requested permission is named as `dupin ext revision` names it, such as `http:https://api.example.com` or `exec:git`, and lists the macOS access or resource selection it needs. It also shows what widens it: the HTTP methods, the file access, the row fields, the calendar and completed-reminder day ranges, and whether a command's output is read, it runs in the background or it uses your SSH agent. It does not show storage quota, retention or `outputBytes`. The report leaves out paths, programs, arguments and error detail, so follow a failure up with `check`. `doctor` does not read your settings or current grants, and asks for no access.

<details>
<summary>What they do</summary>

`check` loads the folder as the launcher does, has the extension host compile it, runs the module's top-level code, confirms it exports `search` or `items`, and reports which. `run` answers one query from `search` and the `items` catalogue, printing the rows under their sections with their actions. An empty `--query` lists the catalogue. When a [`catalogueFirst`](./extension-api.md#itemsctx) package's `search` fails, the catalogue matches are still printed, with the error. `run` answers no host requests: each fails as `unavailable`. To answer them from a fixture and check multiple steps against stated expectations, use `dupin ext test`.

[`crates/dupin-js-runtime/tests/fixtures`](../../crates/dupin-js-runtime/tests/fixtures) holds extensions that break each limit, for comparison.

</details>

<details>
<summary>JSON output and diagnostics</summary>

```sh
dupin ext run examples/extensions/word-count-js --query 'two words' --json
```

With `--json`, `run` prints the answer in the [protocol](../plugin-protocol.md)'s `results` shape, each row with its `section`, `icon` or `image`, and `detail` beside it, and each `run` action's effect as `{"kind": "run", "handler", "data"}`. A failure carries a diagnostic an agent can act on:

```json
{
	"error": "main.js: `items[1].title` must be a string, not a number",
	"diagnostic": {
		"code": "invalid-field",
		"message": "must be a string, not a number",
		"file": "main.js",
		"field": "items[1].title",
		"hint": "Convert values with `String(value)`."
	}
}
```

`code` is stable; `file` is relative to the folder (`package.json` for a manifest problem, with `field` naming the key, such as `dupin.keyword`), and `line` and `column` are present when the problem has a source position.

</details>

## Testing and rendering

```sh
dupin ext test greeter
dupin ext test greeter --update
dupin ext render greeter greeter/fixtures/search.json search.png
```

`dupin ext test` replays every [fixture](#fixtures) in `fixtures/` and compares each step with its `expect`; `--update` rewrites the expectations to what the steps produced. `dupin ext render` renders the panel after step `N` (counting from 1), or the last step, as a PNG. Rendering only draws the panel to a file; it has nothing to do with [Snapshots](./snapshots.md), which save results in the launcher.

```text
FAIL fixtures/search.json
  step 1, query "Dupin":
    rows[0].title: expected "Hello, Dupin!", got "Hi, Dupin!"
1 fixture: 0 passed, 1 failed
```

<details>
<summary>How test runs, and its results</summary>

`test` loads and compiles the package as the launcher does, then runs each step through the sandboxed extension host, with host requests going through the broker as they would in the launcher.

| Flag       | Does                                                                                                                               |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `--update` | Rewrites each fixture whose steps all ran so every step expects what it produced, and passes it (only when that changes the file). |
| `--json`   | Prints the report as JSON.                                                                                                         |

Each difference names the path in the outcome and both values; something the outcome has that the expectation doesn't name is `unexpected`, and something it lacks is `got nothing`. A step that can't run, such as selecting a row the answer doesn't have, stops its fixture. `test` exits non-zero when any fixture fails or can't be read.

`--json` prints `{ "package", "passed", "fixtures": [{ "file", "passed", "updated", "steps": [{ "step", "action", "passed", "outcome", "differences", "problem" }] }] }`, and a fixture that can't be read has a `diagnostic` instead of `steps`.

</details>

<details>
<summary>How render draws</summary>

`render` answers host requests from the fixture's `replies`, through the broker and with the fixture's `consent`, exactly as `test` does, so `search` and `items` show what they would in the launcher.

`render` starts this Dupin binary headless in a scratch home containing only a copy of the package's `package.json` and modules, with **Extensions** enabled and nothing else from your configuration, history or Mac. It types each query after the keyword, moves the selection as the steps specify and saves the rendered panel. A package Dupin ships for a built-in, such as Calendar or Calculator, runs as that built-in just as it does in the launcher: `render` turns the built-in on, types the query after its keyword (or in the main search for one that answers there), and passes the package the fixture's `preferences` in place of the built-in's settings along with only the grants the fixture's `consent` gives. It activates each step's `push` and `run` actions from the row's action panel, fills in and submits forms and closes pages using the keys a person would press, so the panel shows the opened page and any toast; a `clipboard` event reaches the package just like a real copy at its step. A step whose action returns `hide` or `paste` leaves the panel as it would next open, on an empty main search, so render an earlier `--step` to capture what it acted on. Copy, Paste, Open URL and Reveal actions and other events change nothing on screen and aren't replayed. To show what the package had stored before the first step, seed `replies.storage` with it.

The fixture's theme, panel width, scale and, if specified, height are used; otherwise the panel uses its natural height. The guest sees the fixture's clock, seed and time zone, and Dupin formats relative `time` labels using the same clock, so two renders of the same fixture on one Mac produce identical bytes on any day. Every build of Dupin can render, including the released app; only a build made with `--no-default-features` omits Rune's headless renderer, in which case `render` fails with `render-failed`. `--json` prints `{ "png", "step", "width", "height", "scale", "shown" }`, where `shown` is every text string the panel displays in layout order.

`--record DIR` also records the replay up to the same step as `DIR/frame_0000.png` and onwards, at 10 frames per second at the fixture's scale and at least 720 points tall (so the panel has room to grow), with the keys it pressed in `DIR/script.json` (Rune's script format). A recording presses keys at a pace a reader can follow, slower than a still needs; the still at `output.png` is the same either way. `scripts/docs-images.nu` turns such a recording into a clip for these docs.

</details>

## Benchmarking

Run `dupin ext bench greeter --iterations 10 --json` to time the same sandboxed replays as `ext test`. Each fixture runs five times by default (1–20). Each run starts with fresh simulated services and a fresh helper. A failed step or expectation stops the benchmark without rewriting fixtures. The command checks a 60-second budget between runs, between steps and during cancellable calls.

The report numbers fixtures in the same sorted order as `ext test`. It gives nearest-rank p50 and p95 wall times in nanoseconds for each replay and step. Replay totals include service setup, helper startup and comparisons. Timing stops before sampling the helper and shutting it down. Step times cover the action, including any helper startup it triggers, before comparing expectations. Package loading and fixture parsing are outside the timings. With fewer than 20 samples, p95 is the slowest run.

Each entry in `runs` gives the wall time (`wallNs`). On macOS, `finalHelperCpuNs` and `finalHelperPeakBytes` give the final helper process’s CPU time and peak physical footprint since launch, sampled after the last step. These include startup and runtime overhead. They exclude Dupin itself and any earlier helper replaced during that replay. Unavailable measurements are `null` in JSON and omitted from text.

Reports omit fixture contents and filenames. Use `ext test` locally to inspect queries, results or failures. These timings measure the fixture harness and extension together, and exclude live service latency and panel rendering.

## Fixtures

A fixture is one JSON file in `fixtures/`, read in name order: a format version, what the host services answer, and the steps with what each should produce.

```json
{
	"fixture": 1,
	"steps": [{ "query": "Dupin", "expect": { "rows": [{ "id": "#0", "title": "Hello, Dupin!" }] } }]
}
```

| Key           | Value                                                                                |
| ------------- | ------------------------------------------------------------------------------------ |
| `fixture`     | Required. The format version, `1`.                                                   |
| `description` | Optional text for people.                                                            |
| `environment` | Optional. The clock, time zone and render settings; see [Environment](#environment). |
| `replies`     | Optional. What the host services answer; see [Replies](#replies).                    |
| `preferences` | Optional. What every call sees in `ctx.preferences`.                                 |
| `steps`       | Required. 1–64 [steps](#steps), the first a `query` or `kind`.                       |

<details>
<summary>Every key, and a fuller example</summary>

Symbolic links are refused, so a fixture can't make the runner read outside the package.

```json
{
	"fixture": 1,
	"description": "Shows whether the repository is archived.",
	"environment": { "now": "2026-01-01T09:00:00Z", "timeZone": "Europe/London" },
	"replies": {
		"http": [
			{
				"request": { "url": "https://api.github.com/repos/dupinapp/dupin" },
				"response": { "json": { "archived": false } }
			}
		]
	},
	"steps": [
		{
			"query": "dupin",
			"expect": { "rows": [{ "id": "#0", "title": "Active repository", "actions": [] }] }
		},
		{ "select": 0 }
	]
}
```

| Key           | Value                                                                                                                                                                                    |
| ------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `fixture`     | Required. The format version, `1`. A fixture of another version is reported, not guessed at.                                                                                             |
| `description` | Optional text for people.                                                                                                                                                                |
| `environment` | Optional. What the run would otherwise take from this Mac; see [Environment](#environment).                                                                                              |
| `replies`     | Optional. What the host services answer; see [Replies](#replies). Left out, every host request fails as `unavailable`.                                                                   |
| `preferences` | Optional. What every call sees in [`ctx.preferences`](./extension-manifest.md#preferences) over the declared defaults, such as a bundled port's config.jsonc settings. `{}` if left out. |
| `steps`       | Required. 1–64 steps, the first a `query` or `kind`. Each has exactly one of `query`, `select`, `activate`, `kind`, `event`, `back`, `fill` or `submit`, plus an optional `expect`.      |

A fixture's `preferences.snippets` entries, each with a `source` of `config` or `stored`, are what the [`snippets`](./extension-permissions.md#snippets) service validates and updates; changes are passed back in subsequent calls' preferences, just as Dupin passes them to the shipped package.

</details>

### Steps

Each step does one thing and may `expect` what it produced; only the keys `expect` names are compared.

| Step                                  | Does                                              |
| ------------------------------------- | ------------------------------------------------- |
| `{ "query": "…" }`                    | Types a query and waits for the answer.           |
| `{ "select": 2 }`                     | Selects a row, counting from 0.                   |
| `{ "activate": "Copy" }`              | Chooses the selected row's action by title or ID. |
| `{ "event": "clipboard", "data": … }` | Delivers an event to the package.                 |
| `{ "back": true }`                    | Closes the page on top, as Esc does.              |
| `{ "fill": { "title": "Tea" } }`      | Fills in the form on screen by field ID.          |
| `{ "submit": true }`                  | Submits the form on screen, as ⌘Enter does.       |
| `{ "kind": { "action", "input" } }`   | Hands another package's value to your action.     |

A `kind` step stands for a [handoff](./advanced.md#passing-a-result-to-another-extension): the `text` or `url` of another package's row, handed to your action because the user's configuration names both packages. It doesn't stand for a row from Dupin's own sources, which are all apps and files, and it can't test `app` or `file` actions. A fixture doesn't show the confirmation Dupin asks before every handoff, or check that the user's configuration offers your action.

<details>
<summary>What each step does and produces</summary>

| Step                                  | Does                                                                                                                                                                                                         | Its outcome                                                                                                                              |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `{ "query": "…" }`                    | Types the query after the keyword, or on the page on top, replacing the last, and waits for the answer. The first row is selected.                                                                           | `rows`, `selected` when there are rows, `view` on a page, and `error` when the search or view failed.                                    |
| `{ "select": 2 }`                     | Selects a row, counting from 0.                                                                                                                                                                              | `selected`                                                                                                                               |
| `{ "activate": "Copy" }`              | Chooses the selected row's action with this title or ID. A `run` action calls the package's `actions` handler as Enter does, and a `push` opens its view; Copy and Open URL are recorded, never carried out. | `effect`, and for `run`, `toasts` or `error`; for a `push`, or a `run` that moved or changed a page, also `rows`, `selected` and `view`. |
| `{ "event": "clipboard", "data": … }` | Calls `events[event](data)`, as a watch Dupin keeps for the package would.                                                                                                                                   | `invalidated` when the handler invalidated the catalogue, `error` when it failed.                                                        |
| `{ "back": true }`                    | Closes the page on top, as Esc does.                                                                                                                                                                         | `rows`, `selected` and, if still on a page, `view`.                                                                                      |
| `{ "fill": { "title": "Tea" } }`      | Fills in the form on screen by field ID: a field's text, a checkbox's `true` or `false`, or the `value` of a select's option.                                                                                | `rows` and `view`.                                                                                                                       |
| `{ "submit": true }`                  | Submits the form on screen, as ⌘Enter does: Dupin's own checks first, then the form's `submit` action.                                                                                                       | `view` with each field's `error`, or what the action did, as for `activate`.                                                             |
| `{ "kind": { "action", "input" } }`   | Calls the `actions` handler that [`provides.kinds`](./advanced.md#extensions) declares, with the one field in `input`, as a handoff from another package would.                                              | `effect`, and `toasts`, `panel` or `error`.                                                                                              |

Any step's outcome also includes `clipboard` (the texts the package wrote to the clipboard during it), `windows` (each frame it moved the focused window to) and `storage` (the whole store as each record's `data`, oldest first and without blobs, when the step modified it).

```json
{
	"fixture": 1,
	"replies": { "consent": { "rows:text": "allow" } },
	"steps": [
		{
			"kind": { "action": "inspect", "input": { "text": "A" } },
			"expect": { "toasts": ["Inspected A"] }
		}
	]
}
```

- `input` is exactly one of `text` or `url`, and the action must be declared under that kind with that `field`.
- The step needs `rows:text` or `rows:url`, which counts as allowed when `consent` leaves it out. Set to `"deny"` or `"pending"`, it stops the step with a problem, so there is no `error` to `expect`.
- The input takes what another package's row could hold: `text` of 1 byte to 64 KiB, or a `url` of at most 2,048 bytes that a row can open, which is an `http`, `https` or `dict` URL, or a calendar event's, reminder's or contact's link such as `mailto:`.
- The handler's `ctx` has an empty `query` and a `null` `state`, and the step leaves your rows and pages alone.
- As after a handoff, the action can only show a message, close the panel, paste or `enter` your own command. Anything else, such as `push` or `refresh`, is an `error`, and its toast is dropped with it.
- The step runs the handler without asking.
- `render` presses no keys for the step, so the panel shows neither its toast nor what it stored.

`expect` names any of `rows`, `selected`, `effect`, `toasts`, `panel` (`"hide"` or `"paste"` when an action hides the panel, `{ "enter": { "command", "query" } }` when it enters another command), `clipboard`, `windows`, `storage`, `invalidated`, `error` and `view`. Only the keys it names are compared, each as canonical JSON, and a key the outcome lacks compares as `null`. A returned `paste` that the package may not make gives a `panel` of `"hide"` and an `error`, since Dupin then only hides the panel and says why.

</details>

<details>
<summary>Outcome shapes</summary>

- `view` is the page on top: `{ "name", "title", "depth", "state", "type", "emptyText" }`, where `type` is `list`, `detail` or `form` and `state` and `emptyText` appear only when the page has them. A form's `view` also includes `submit` (its submit key's title) and `fields`, each `{ "id", "type", "title", "value", "required", "error" }`, with `required` and `error` only when they apply. A detail page's single row, `detail`, carries its title, detail and actions.
- A row is `{ "id", "title", "subtitle", "answer", "accessories", "aliases", "keywords", "icon", "image", "section", "detail", "actions" }`, with each optional field included only when present. `detail` is `{ "image", "markdown", "metadata" }`, and each action is `{ "title", "copy" | "paste" | "url" | "run" | "push" }`, with `"template": true` for a template (whose text the outcome shows unfilled). `id` is the item's own ID or `#0`, `#1` and so on.
- An `error` is the diagnostic: `code`, `message`, `file`, `field`, `line`, `column` and `hint`, as `dupin ext run --json` reports it.

</details>

<details>
<summary>How steps run</summary>

A step's `activate` may name an action by the ID the launcher gives it: `copy`, `paste` and `open` for a row's first Copy, Paste and Open URL, and `action-<index>` for the others.

A query step responds just as the keyword does: `search`'s rows for a non-blank query, then the `items()` catalogue's matches, ranked by Dupin's own matcher (without usage history, which a fixture doesn't have) and dropping their `section` once ranked, then its web searches filled with the query.

The fixture preserves the catalogue across steps just like the launcher, so an `activate` or `event` step whose handler calls `items.invalidate()` has `invalidated: true` in its outcome, and the next query calls `items` with `reason` `"invalidated"` and the cursor and applies the returned update. A package inside Dupin's bundled extensions directory, such as the repository's `extensions/`, replays as that bundled package just as the launcher runs it: with its own storage and the ability to enter another package's command, which only bundled packages may do.

</details>

### Environment

| `environment` key | Default                        | Fixes                            |
| ----------------- | ------------------------------ | -------------------------------- |
| `now`             | `"2026-01-01T09:00:00Z"`       | The clock, which doesn't move.   |
| `seed`            | `1`                            | `Math.random`.                   |
| `timeZone`        | `"UTC"`                        | The extension host's time zone.  |
| `locale`          | `"en-GB"`                      | `LANG` for the headless render.  |
| `theme`           | `"dark"`                       | `render`'s appearance.           |
| `window`          | `{ "width": 680, "scale": 2 }` | `render`'s panel size and scale. |

<details>
<summary>Every key in full</summary>

| `environment` key | Default                        | Fixes                                                                                                      |
| ----------------- | ------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| `now`             | `"2026-01-01T09:00:00Z"`       | The clock, in UTC with optional milliseconds. `Date.now()` and `new Date()` return it and it doesn't move. |
| `seed`            | `1`                            | `Math.random`, which returns the same numbers for the same seed.                                           |
| `timeZone`        | `"UTC"`                        | The extension host's time zone, a tz database name this Mac has, for local-time `Date` methods.            |
| `locale`          | `"en-GB"`                      | `LANG` for the headless render. The guest has no `Intl`, so no answer depends on it yet.                   |
| `theme`           | `"dark"`                       | `render`'s appearance, `dark` or `light`.                                                                  |
| `window`          | `{ "width": 680, "scale": 2 }` | `render`'s panel width (400–1200 points), scale (1–3) and, optionally, `height` (60–2000 points).          |

</details>

### Replies

`replies` answers host requests in place of this Mac, by service: `http`, `files`, `exec`, `storage`, `clipboard`, `dictionary`, `calculator`, `calendar`, `contacts`, `windows`, `context` and `audio`, plus `consent` for your decision on each scope. A request with no reply fails rather than reaching the network, a program or your files.

<details>
<summary>Every reply</summary>

Every request still goes through the broker, against the scopes `package.json` declares, so an undeclared origin, a method or path out of scope, or a clipboard read while typing fails exactly as in the launcher, before any reply is looked up.

| `replies` key | Value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `http`        | `[{ "request": { "method", "url" }, "response": { "status", "headers", "body" or "json" } }]`. `method` defaults to `GET` and `status` to `200`; the URL must match exactly. Any other request fails with `network`.                                                                                                                                                                                                                                                                                              |
| `files`       | Each declared `files` scope's contents by name: a string for a `file` scope, or an object of relative paths and texts for a `directory` scope. Each scope is bound to a scratch folder holding exactly these files, empty when left out. `files.root` reports a scope that names its `path` under `~/` as if the home folder were `/Users/dupin`, and any other as `/fixture/<name>`, so its answers are the same on every Mac; an undecided scope that names its path is missing, as a folder this Mac lacks is. |
| `exec`        | `[{ "profile", "args", "status", "stdout", "stderr" }]`. `profile` is the declared name, `@script:` included; `args`, if given, must equal the arguments after the inputs fill the template. Nothing is run.                                                                                                                                                                                                                                                                                                      |
| `storage`     | The `data` of each record the package's storage holds when the fixture starts, oldest first, stored within its declared quota in a scratch store that ends with the fixture.                                                                                                                                                                                                                                                                                                                                      |
| `clipboard`   | What a clipboard read returns, such as `{ "type": "text", "text": "…" }`, or `null` for an empty clipboard. Watched copies come as `event` steps.                                                                                                                                                                                                                                                                                                                                                                 |
| `dictionary`  | Each term's entries, in the [dictionary](./extension-permissions.md#dictionary)'s shape. Any other term fails with `unavailable`.                                                                                                                                                                                                                                                                                                                                                                                 |
| `calculator`  | Each expression's answer, in the [calculator](./extension-permissions.md#calculator)'s shape, or `null` for one it doesn't answer. Any other expression fails with `unavailable`.                                                                                                                                                                                                                                                                                                                                 |
| `calendar`    | The events a read can see, in the [calendar](./extension-permissions.md#calendar)'s shape; a read returns those overlapping its range that match its `query`, in its `order`. Whole days are counted from `now` in UTC.                                                                                                                                                                                                                                                                                           |
| `contacts`    | `[{ "id", "name", "organization", "emails": [{ "label", "value" }], "phones": [{ "label", "value" }] }]`: the cards a read sees, in the order Contacts would list them, as the service reads them before it bounds them and builds their links; all but `id` may be left out. Left out, every read fails with `unavailable`.                                                                                                                                                                                      |
| `windows`     | `{ "displays": [...], "focused": … }`: the displays and the focused window, in the [windows](./extension-permissions.md#windows) service's shape, or `null` for no window. A move goes through the same bounds as on a Mac and updates `focused`, so the next step sees where it went.                                                                                                                                                                                                                            |
| `context`     | `{ "frontmost": …, "document": … }`: the app and the file in the [context](./extension-permissions.md#context) service's shapes, each `null` or left out for none.                                                                                                                                                                                                                                                                                                                                                |
| `audio`       | `{ "outputs": [...], "inputs": [...], "volumeSteps": 16 }`: the sound devices in the [audio](./extension-permissions.md#audio) service's shape, and, optionally, how many steps a device rounds volume to (as many do). Choosing a default, volume or mute goes through the same checks as on a Mac and updates them, so the next step sees the change.                                                                                                                                                           |
| `consent`     | Your decision on each declared scope, named as grant files name it: `"allow"`, `"deny"` (granted, then revoked) or `"pending"` (`needs-consent`). Omitted scopes are allowed, and macOS access counts as allowed. Naming a scope the package doesn't declare is an error.                                                                                                                                                                                                                                         |

</details>

## Through MCP

[`dupin mcp --workspace DIR`](./mcp.md#extension-tools) offers `ext_check`, `ext_run`, `ext_test` and `ext_render` to an agent for packages inside `DIR`.

<details>
<summary>How they differ from the commands</summary>

They are the same commands as above, offline: no build runs, nothing is written to the workspace (`ext_test` never updates), no grants you made in Dupin apply, and nothing prompts macOS for access. `ext_render` returns the PNG directly.

</details>
