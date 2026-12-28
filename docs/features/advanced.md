# Advanced composition

`advanced` in `config.jsonc` customizes how Dupin's searches are composed: which matcher and sorter a source uses, which additional sources the main search includes, and which actions every row of a kind gets, in what order. This composition follows the model of Shougo Matsushita's [ddu.vim](https://github.com/Shougo/ddu.vim).

## Open it

Edit the `advanced` object in `config.jsonc`; Settings → Search shows what it sets.

## What you see

- In Settings → Search, a read-only summary of the composition configured in `advanced`.
- Rows matched and ordered by the matcher and sorter you chose.
- In the main search, results from the sources you appended, below the apps.
- In the action screen, the actions you added to a kind, listed after the kind's built-in actions and before those added by default by enabled packages.
- In the action screen, a kind's actions in the order you specified, excluding any you hid.

## What you can do

| Key / action                                                          | What it does                                                                                   |
| --------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| <kbd>→</kbd> at the end of the input, <kbd>⌘K</kbd>, or <kbd>⌃K</kbd> | Opens the action screen, listing the actions you added to the row's kind in the order you set. |
| A `script` action                                                     | Runs the [script command](./scripts.md) with the row's value as its one argument.              |
| A `url` action                                                        | Opens the URL with the row's value filled in.                                                  |
| An `extension` action                                                 | Runs the extension's kind action on the row's value, once you allow it.                        |
| <kbd>↩</kbd>, <kbd>⌘↩</kbd>, <kbd>⌘Y</kbd>, **Send to…**              | Unchanged: they run the row kind's default behavior even if you hid the corresponding action.  |

Other keys work as they do everywhere in the panel; see [Keys](../usage.md#keys).

## Notes

- Each object changes only the parts it specifies; without one, Dupin behaves the same as with an empty file.
- Hiding an action only removes it from the action screen; see [Hide and order](#hide-and-order).
- An invalid `advanced` makes `config.jsonc` invalid; see [Problems](#problems).
- With the [Home Manager module](../configuration.md#nix), write it under `settings.advanced`, which locks the whole object in Settings.

<details>
<summary>More notes</summary>

- Only `apps` and `folder` take a matcher or sorter.
- Extension rows never receive `file` or `app` actions. The source cannot see which actions you add. To send a text or URL field to a second extension, name both packages in [a handoff](#passing-a-result-to-another-extension).

</details>

## Configuration

```jsonc
{
	"advanced": {
		"sources": {
			"apps": { "matcher": "builtin.prefix" },
		},
		"kinds": {
			"url": {
				"actions": [
					{ "title": "Open in the Wayback Machine", "url": "https://web.archive.org/web/{url}" },
				],
			},
			"file": {
				"hide": ["quick-look"],
				"order": ["reveal"],
			},
		},
	},
}
```

| Key                             | Changes                                                                               |
| ------------------------------- | ------------------------------------------------------------------------------------- |
| `advanced.sources.<source>`     | A source's [matcher and sorter](#sources).                                            |
| `advanced.commands.default`     | What [the main search](#the-main-search) searches besides apps.                       |
| `advanced.kinds.<kind>.actions` | [Actions](#kind-actions) added to every row of a kind.                                |
| `advanced.kinds.<kind>`         | Which of a kind's actions the action screen [hides and lists first](#hide-and-order). |
| `advanced.kinds.finder_tags`    | The [Finder tags](#finder-tags) offered as actions on files and folders.              |

<details>
<summary>How composition works, and a fuller example</summary>

Every built-in search is a composition: sources produce items, filters match and sort them, and kinds provide each row's actions. `advanced` overrides parts of that composition while leaving the rest at feature defaults. Settings → Search displays the active `advanced` composition read-only; edit `config.jsonc` to change it.

```jsonc
{
	"advanced": {
		"sources": {
			"apps": { "matcher": "builtin.prefix" },
		},
		"commands": {
			"default": { "append_sources": ["files"] },
		},
		"kinds": {
			"file": {
				"actions": [{ "title": "Open in Zed", "script": "open-in-zed" }],
			},
			"url": {
				"actions": [
					{ "title": "Open in the Wayback Machine", "url": "https://web.archive.org/web/{url}" },
				],
			},
		},
	},
}
```

</details>

## Sources

`advanced.sources.<source>` sets the `matcher` and `sorter` of `apps` (installed apps) or `folder` ([folder browsing](./folder-browsing.md)).

| Key       | Default             | Values                                                                                                |
| --------- | ------------------- | ----------------------------------------------------------------------------------------------------- |
| `matcher` | `builtin.fuzzy`     | `builtin.fuzzy`, `builtin.prefix`, `builtin.kana`, or a [package's](#extensions) `<package>/<filter>` |
| `sorter`  | `builtin.relevance` | `builtin.relevance`, `builtin.title`, or a [package's](#extensions) `<package>/<filter>`              |

<details>
<summary>Every source, and what the built-ins do</summary>

| Source           | Is                                                     | Takes filter stages |
| ---------------- | ------------------------------------------------------ | ------------------- |
| `apps`           | Installed apps, the main search                        | Yes                 |
| `files`          | Spotlight file search                                  | No                  |
| `files.contents` | Spotlight content search, `in`                         | No                  |
| `folder`         | [Folder browsing](./folder-browsing.md)                | Yes                 |
| `recent`         | [Recent items](./recent-items.md)                      | No                  |
| `recent.folders` | [Recent folders](./files.md#recent-folders), `folders` | No                  |

Only `apps` and `folder` match their own candidates; Spotlight and recent items search through their own indexes and accept neither stage.

| Built-in            | Does                                                                                                                                                                                                      |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `builtin.fuzzy`     | Finds the query's letters in order, prioritizing prefixes, word starts, and consecutive runs, and ranking any name or word starting with the query above all other matches regardless of usage frequency. |
| `builtin.prefix`    | Finds only names, or words in them, that start with the query, ignoring case.                                                                                                                             |
| `builtin.kana`      | Adds Japanese readings and a limited typo fallback to fuzzy matching.                                                                                                                                     |
| `builtin.relevance` | Shows the best matches first, and usage history moves what you pick up.                                                                                                                                   |
| `builtin.title`     | Orders the matches by name, ignoring case, and usage history leaves that order alone.                                                                                                                     |

A browsed folder keeps its folders first under either sorter.

</details>

### Japanese matching

Set `advanced.sources.apps.matcher` or `advanced.sources.folder.matcher` to `"builtin.kana"`. For example, `かめら`, `カメラ`, `kamera` and `かmeラ` all find `カメラ`. The highlights stay on the original title. Matching runs locally and needs no extension permissions.

The matcher looks for a continuous reading in either direction. It uses common spellings such as `shi`, `chi` and `tsu`, combines small kana (`キャット` → `kyatto`) and repeats the vowel for a long mark (`メール` → `meeru`). Other romanisations, such as `si` or `tu`, and half-width katakana are not converted. It leaves kanji as written and does not infer their readings.

If neither the original nor the reading matches a title, the matcher also accepts one substitution or adjacent swap after the first letter of a whole name, such as `safrai` for `Safari`. Both spellings must contain only ASCII letters and be 5 to 32 letters long after conversion. These results get a lower score than normal matches and have no highlights.

## The main search

`advanced.commands.default` `append_sources` lists additional sources that the main search queries after apps: `files` and `files.contents` append Spotlight results (up to `file_limit`) below the app results.

<details>
<summary>What can't be appended</summary>

`apps` is already the main search's primary source, `folder` only lists a folder being browsed, and `recent.folders` answers only its own keyword, so none of them can be appended. A source whose feature is disabled—such as `recent` while recent items are off (the default)—is skipped with a notice. Extensions are not sources here: a package's catalogue joins the main search only when its manifest opts in (`defaultSearch`).

</details>

## Kind actions

`advanced.kinds.<kind>.actions` adds up to 16 actions to every row of a kind (`text`, `url`, `file`, or `app`), placed after the kind's built-in actions in the action screen. Each entry has a `title` and one of `script`, `url`, or `extension`.

<details>
<summary>Kinds, keys, and placeholders</summary>

Enter, ⌘Enter, and Send to… are unchanged.

| Kind   | Rows              | Value passed    | URL placeholders   |
| ------ | ----------------- | --------------- | ------------------ |
| `text` | Text              | The text        | `{text}`           |
| `url`  | URLs              | The URL         | `{url}`            |
| `file` | Files and folders | The file's path | `{path}`, `{name}` |
| `app`  | Apps              | The app's path  | `{path}`, `{name}` |

| Key         | Runs                                                                                                                                                                                            |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `script`    | The file name of a [script command](./scripts.md) in the scripts folder, invoked with the row's value as its single argument (the script should declare one, such as `# @dupin.argument path`). |
| `url`       | An `http` or `https` URL with a host, opened with the row's value percent-encoded into placeholders after the host. `{name}` is the file name.                                                  |
| `extension` | An [extension's](#extensions) kind action, `<package>/<name>`.                                                                                                                                  |

</details>

<details>
<summary>Which rows get them</summary>

Dupin locates the script when the action runs, and the script's output mode determines whether the panel stays open. A path that is not valid UTF-8 receives no configured actions, since it would reach the script or URL as a different path.

`file` and `app` actions appear on rows from Dupin's built-in sources: app search, file and content search, folder browsing, and recent items. An [extension](./extensions.md)'s row is treated as text if it copies text as written and as a URL if it opens one, so the first text it copies and the first URL it opens receive `text` and `url` actions. Only you can trigger these actions; the extension never learns they exist. A path named by an extension (`file`) is not verified for extension access, so it receives no `file` or `app` actions.

</details>

### Passing a result to another extension

Suppose an extension called `bookmarks` lists your links, and another called `url-router` provides a `choose` action for URLs. Nothing passes between them until you name both in your configuration.

```jsonc
{
	"advanced": {
		"kinds": {
			"url": {
				"actions": [
					{
						"title": "Choose browser…",
						"from_extension": "bookmarks",
						"extension": "url-router/choose",
					},
				],
			},
		},
	},
}
```

On one of the URL rows from `bookmarks`, press <kbd>⌘K</kbd>, choose **Choose browser…** and confirm sending the URL to `url-router`. The confirmation names both packages and shows the value that will be sent. Control characters, invisible characters and leading or trailing spaces appear as `⟨U+…⟩`. A value that takes more than 500 characters to show appears as its first and last 250, with a note between them saying how many more are sent. The recipient needs its own permission for the `url` field of `rows:url`, which you can allow in Settings → Extensions.

`from_extension` names one package. Use `bundled:` before the name for a bundled source. Only the first ordinary copy value of a text row or the first open URL of a URL row can cross this boundary. Dupin checks the receiving action's declaration and permission. It sends that one field and leaves behind the original query, page state, file handles and permissions. A recipient with network or command permissions may pass the value on, so review those permissions before confirming.

If either extension changes, is turned off or blocked, or loses access before you confirm, nothing is sent. If that happens while the action runs, Dupin drops its result and says so. It cannot recall anything the action has already done.

The recipient can report a result, close the panel, paste with permission or enter its own command. Dupin rejects attempts to update the source page, change its navigation or enter a third command.

## Finder tags

`advanced.kinds.finder_tags` lists up to eight tag names. Each one gives file and folder rows an **Add Finder tag** and a **Remove Finder tag** action in <kbd>⌘K</kbd> ([what they do](./file-actions.md#finder-tags)).

```jsonc
{
	"advanced": {
		"kinds": {
			"finder_tags": ["To read", "Work"],
		},
	},
}
```

Each name is one line without outer whitespace, listed once; names that count as [one tag](./file-actions.md#finder-tags) may only be listed once. The actions come after the file's own, and [`hide` and `order`](#hide-and-order) don't take them.

## Hide and order

`advanced.kinds.file` and `advanced.kinds.app` accept `hide` and `order`, both lists of action IDs. `hide` removes actions from the action screen. `order` places listed actions first in the given order, with all other actions following in their usual place.

```jsonc
{
	"advanced": {
		"kinds": {
			"file": {
				"hide": ["quick-look", "compress"],
				"order": ["reveal", "open"],
			},
		},
	},
}
```

| Key     | Takes                                                     | Does                                                                                      |
| ------- | --------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `hide`  | Action IDs of the kind, or `<package>/<action>`, up to 32 | Removes them from the action screen. Their keyboard shortcuts still run them.             |
| `order` | The same                                                  | Lists them first in this order, followed by the rest as usual, with Send to… always last. |

<details>
<summary>Every action ID</summary>

The IDs are stable: they name the same action in every release.

| Kind   | ID             | Action                                     |
| ------ | -------------- | ------------------------------------------ |
| `file` | `open`         | Open, which <kbd>↩</kbd> runs              |
| `file` | `browse`       | Browse, on folders only                    |
| `file` | `open-with`    | Open with…                                 |
| `file` | `reveal`       | Reveal in Finder, which <kbd>⌘↩</kbd> runs |
| `file` | `quick-look`   | Quick Look, which <kbd>⌘Y</kbd> runs       |
| `file` | `copy`         | Copy                                       |
| `file` | `copy-name`    | Copy name                                  |
| `file` | `rename`       | Rename…                                    |
| `file` | `move-to`      | Move to…                                   |
| `file` | `copy-to`      | Copy to…                                   |
| `file` | `duplicate`    | Duplicate                                  |
| `file` | `compress`     | Compress                                   |
| `file` | `trash`        | Move to Trash                              |
| `app`  | `open`         | Open, which <kbd>↩</kbd> runs              |
| `app`  | `reveal`       | Reveal in Finder, which <kbd>⌘↩</kbd> runs |
| `app`  | `quick-look`   | Quick Look, which <kbd>⌘Y</kbd> runs       |
| `app`  | `pin`          | Pin to Recent Items                        |
| `app`  | `unpin`        | Unpin from Recent Items                    |
| `app`  | `forget-usage` | Forget Usage on This Mac                   |

File rows list these actions in this order by default. `rename` through `compress` appear only for paths with valid UTF-8 names, `browse` only on folders, `pin` and `unpin` only while [recent items](./recent-items.md) are enabled, and `forget-usage` only for apps with [local history](./apps.md#search-history-controls); listing an ID that a row does not have has no effect on that row.

</details>

<details>
<summary>Keys, composed actions, and the other kinds</summary>

Hiding an action never disables it. <kbd>↩</kbd> and <kbd>⌘↩</kbd> still run `open` and `reveal`, and <kbd>⌘Y</kbd> still runs `quick-look`, so you can keep using a shortcut without showing its row. A hidden action that asks for confirmation is shown only for that prompt.

A [package's kind action](#extensions)—whether you add it in `actions` or the package adds it [by default](#default-kind-actions)—is identified as `<package>/<action>` (matching `extension`); naming one that no package composes onto the kind has no effect. `script` and `url` actions have no ID and remain among the actions you added, after any listed in `order`. Remove them from `actions` to hide them.

`text` and `url` accept neither key: an extension's row lists the extension's own actions, and Dupin's only built-in `text` and `url` actions are the ones triggered by <kbd>↩</kbd>.

</details>

## Extensions

An extension can provide filters and kind actions declared in the `provides` object of its [manifest](./extension-manifest.md). Nothing is composed until `config.jsonc` references it as `<package>/<name>`, except for kind actions marked `default`, which automatically join every row of their kind while the package is enabled ([Default kind actions](#default-kind-actions)):

```jsonc
{
	"advanced": {
		"sources": {
			"apps": { "matcher": "kana/romaji" },
		},
	},
}
```

<details>
<summary>Declaring and exporting them</summary>

`<package>` is the package's `name` in its `package.json`, and each filter or action is exported from the package's entry module.

```jsonc
{
	"advanced": {
		"sources": {
			"apps": { "matcher": "kana/romaji" },
		},
		"kinds": {
			"file": {
				"actions": [{ "title": "Upload", "extension": "uploader/upload" }],
			},
		},
	},
}
```

```json
"dupin": {
	"title": "Kana",
	"keyword": "kana",
	"capabilities": { "rows": { "app": ["title"] }, "query": ["read"] },
	"provides": { "filters": { "romaji": { "stage": "matcher" } } }
}
```

```js
export const filters = {
	romaji(input) {
		return input.candidates
			.map((candidate, index) => ({ index, score: 0, title: toRomaji(candidate.title) }))
			.filter((found) => found.title.startsWith(input.query))
			.map(({ index, score }) => ({ index, score }));
	},
};
```

| Provides                       | Declared with                             | Composed as                                        | Needs                                                         |
| ------------------------------ | ----------------------------------------- | -------------------------------------------------- | ------------------------------------------------------------- |
| `provides.filters.<name>`      | `stage`: `matcher` or `sorter`            | `matcher` or `sorter` of `apps` or `folder`        | `rows:app` or `rows:file` with `title`; `query` for a matcher |
| `provides.kinds.<kind>.<name>` | `field`: `text`, `url`, `name`, or `path` | `"extension": "<package>/<name>"` on a kind action | `rows:<kind>` with that field                                 |

A kind action may also declare `title`, `default`, `confirm`, and—for app actions—`when`:

| Key       | Means                                                                                                                                                                                                                                            |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `title`   | What the action screen calls it when Dupin composes it by default: one line of up to 128 bytes. `default` needs one.                                                                                                                             |
| `default` | `true` composes it onto every row of its kind while the package is on.                                                                                                                                                                           |
| `confirm` | `true` asks before a `file` or `app` action runs, as Move to Trash does, wherever it is composed: “Force Quit “Safari”?”, with the title as the button. A `text` or `url` action takes no notice of it: a handoff always shows its own question. |
| `when`    | `"running"` offers an app action only while the app runs, wherever it is composed.                                                                                                                                                               |

A package's `text` or `url` action is offered only through a [handoff](#passing-a-result-to-another-extension). Dupin's own sources list only apps and files, so composing one without `from_extension`, or marking it `default`, puts it on no row. A fixture's [`kind` step](./extension-testing.md#steps) tests what it does with a handoff.

A matcher returns `{ index, score?, positions? }` for each matching candidate, and a sorter returns every index once in the desired order. `dupin.d.ts` declares `Provides`, `Filters`, `FilterInput`, `FilterMatch`, and `KindActionData`.

</details>

<details>
<summary>How filters run</summary>

A filter receives the titles of one batch of that source's candidates (up to 1,000 candidates of 512 bytes each), and a matcher also receives the query. When sorted by a package, rows keep that order and usage history does not reorder them. Filters run in the package's sandboxed host as you type, without any of the package's capabilities: every host request fails.

Before each batch, Dupin checks with the broker that you have granted the package `rows` for the source's kind (`rows:app` for apps, `rows:file` for a folder) with `title`, plus `query` for a matcher, and drops the result if you revoke either while it runs. Any unapproved request waits in Settings → Extensions.

If the package is not running, does not provide that filter for that stage, lacks the required permissions, takes longer than 250 ms, returns invalid indices, or if the source has more than 1,000 candidates, the source falls back to its built-in stage for that search and Dupin logs the reason once.

</details>

<details>
<summary>How kind actions run</summary>

A kind action is an `actions` export. It appears on rows from Dupin's built-in sources, and on another extension's rows only where you configure a [handoff](#passing-a-result-to-another-extension). When you select it, Dupin asks the broker for `rows:<kind>` with that field (as an action you triggered) and runs `actions[name]({ <field>: value })` like any other package action. Its effects are the normal ones, except in a handoff. If the field is not permitted, Dupin shows why instead.

</details>

### Default kind actions

A package's `default` kind actions follow those added by `advanced.kinds.<kind>.actions`, each package's in the order of their names. They are identified as `<package>/<action>`, so [`hide` and `order`](#hide-and-order) can hide and reorder them just like the kind's own actions:

```jsonc
{
	"advanced": {
		"kinds": {
			"app": {
				"hide": ["running-apps/quit_forcibly"],
				"order": ["open", "running-apps/quit"],
			},
		},
	},
}
```

Adding one explicitly in `advanced.kinds.<kind>.actions` places it in that position with your custom title, and Dupin will not add it a second time.

<details>
<summary>When they show</summary>

Like all package kind actions, default actions appear only on rows from Dupin's built-in sources and only while the package is enabled; turning it off removes them. An action with `when = "running"` is checked when the action screen opens against currently running apps, so typing never waits on it; the action screen for an app that is not running omits it.

</details>

## Problems

Any mistake in `advanced` makes `config.jsonc` invalid and reports the specific problem: at launch Dupin falls back to defaults, and during a reload it keeps the last valid configuration.

<details>
<summary>What counts as a problem</summary>

Any of the following makes `config.jsonc` invalid: an unrecognized key; an unknown source, matcher, or sorter; a stage a source does not accept; a script name containing `/`; a URL template violating these rules; a package filter or action not written as `<package>/<name>`; or `from_extension` on an action that isn't a `text` or `url` action with an `extension` target, or that names the receiving package. The same applies if `hide` or `order` names an ID the kind does not have, lists an ID twice, puts the same ID in both lists, or is set on `text` or `url`. During a reload, Dupin keeps the last valid configuration, including its composition. A missing script is reported when its action runs.

</details>
