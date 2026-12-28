# Extension capabilities

An extension has no access to host services by default. It declares the services it wants under `capabilities` in the `dupin` key of its `package.json`, and you allow each scope in the panel or in Settings → Extensions.

```json
"capabilities": {
	"http": [{ "origin": "https://api.github.com", "methods": ["GET"] }],
	"storage": { "quotaBytes": 1048576 }
}
```

| Capability                         | Scope names                                                      | While you type        | Needs an action you chose                           | macOS access  |
| ---------------------------------- | ---------------------------------------------------------------- | --------------------- | --------------------------------------------------- | ------------- |
| [`http`](#http)                    | `http:<origin>`                                                  | GET and HEAD          | Any other method                                    |               |
| [`files`](#files)                  | `files:<name>`                                                   | Reading, listing      |                                                     |               |
| [`exec`](#exec)                    | `exec:<name>`, `script:<name>`                                   | `background` profiles | Running any other program                           |               |
| [`storage`](#storage)              | `storage`, `storage:sync`                                        | Everything            |                                                     |               |
| [`dictionary`](#dictionary)        | `dictionary`                                                     | Lookups               |                                                     |               |
| [`calculator`](#calculator)        | `calculator`                                                     | Evaluating            |                                                     |               |
| [`snippets`](#snippets)            | `snippets`                                                       |                       | Changing snippets                                   |               |
| [`calendar`](#calendar)            | `calendar`                                                       | Reading events        |                                                     | Calendars     |
| [`reminders`](#reminders)          | `reminders:read`, `reminders:complete`                           | Reading               | Completing one                                      | Reminders     |
| [`contacts`](#contacts)            | `contacts:read`                                                  | Reading               |                                                     | Contacts      |
| [`windows`](#windows)              | `windows:read`, `:list`, `:menu`, `:arrange`, `:focus`, `:press` | Reading, listing      | Moving or focusing a window, running a menu command | Accessibility |
| [`context`](#context)              | `context:frontmost`, `context:document`                          | Reading               |                                                     |               |
| [`apps`](#apps)                    | `apps:read`, `apps:control`                                      | Reading               | Hiding, quitting                                    |               |
| [`audio`](#audio)                  | `audio:read`, `audio:control`                                    | Reading               | Choosing, volume, mute                              |               |
| [`bluetooth`](#bluetooth)          | `bluetooth:read`, `bluetooth:connect`                            | Reading               | Connecting, disconnecting                           | Bluetooth     |
| [`extensions`](#extensions)        | `extensions:read`, `extensions:install`, `extensions:remove`     | Reading, searching    | Installing, updating, restoring, removing           |               |
| [`clipboard`](#clipboard)          | `clipboard:read`, `:write`, `:watch`, `:fulltext`, `:paste`      | Watching              | Reading, writing, pasting                           | Yes           |
| [`rows`, `query`](#rows-and-query) | `rows:<kind>`, `query`                                           | Filters               | Kind actions                                        |               |

<details>
<summary>Every capability declared</summary>

```json
"capabilities": {
	"http": [{ "origin": "https://api.github.com", "methods": ["GET"] }],
	"files": { "notes": { "kind": "directory", "access": ["read", "list"] } },
	"exec": { "git-status": { "program": "/usr/bin/git", "args": ["-C", "{path}", "status"], "output": true, "background": true }, "@script:open-in-zed": {} },
	"storage": { "quotaBytes": 1048576, "retentionDays": 30 },
	"clipboard": ["read", "write", "watch", "paste"],
	"dictionary": ["lookup"],
	"calculator": ["evaluate"],
	"snippets": ["write"],
	"calendar": { "access": ["read"], "pastDays": 0, "futureDays": 30 },
	"contacts": ["read"],
	"windows": ["read", "arrange"],
	"context": ["frontmost", "document"],
	"apps": ["read", "control"],
	"audio": ["read", "control"],
	"bluetooth": ["read", "connect"],
	"extensions": ["read", "install", "remove"],
	"reminders": { "access": ["read", "complete"], "completedDays": 7 },
	"rows": { "app": ["title"], "file": ["path"] },
	"query": ["read"]
}
```

Watching the clipboard runs in the background; `windows:read` covers the displays and the focused window; `storage` reads, writes and deletes all work while you type. Reading and watching the clipboard require macOS permission for Dupin to paste from other apps; pasting requires Accessibility.

</details>

## Asking for more

Dupin checks every request against the declaration, the version you allowed and your choices.

- A declaration is the most an extension can get; each item in it is a scope you allow individually.
- Turning an extension on grants nothing. When it asks for access, you can allow it or deny it.
- Review commands, scripts and network access in **Settings → Extensions**. If the extension declares HTTP, review the data it can read there too. A new revision needs your approval for these again.

[Permissions](./permissions.md#extensions) and [Capability broker](../capability-broker.md) have the full rules.

<details>
<summary>The rules in full</summary>

- **A declaration is the most an extension can get.** Anything malformed, unknown or out of range rejects the package with a diagnostic naming the field, such as `dupin.capabilities.http[0].origin`.
- **Each item is a scope you allow individually**: one origin, one named folder or one profile. Its name, such as `http:https://api.github.com`, `files:notes`, `exec:git-status`, `script:open-in-zed`, `storage`, `clipboard:read`, `dictionary`, `calculator`, `snippets`, `calendar`, `contacts:read`, `windows:arrange`, `context:document`, `rows:file` or `query`, is what errors, Settings and grant files call it.
- **It starts off.** A new third-party extension waits for you to turn it on, even if it declares no capabilities. Dupin shows **Turn on _Name_?** from its manifest without evaluating the module. Press <kbd>↩</kbd> to turn it on and search with the text you typed. This grants no scopes. You can also turn it on in Settings → Extensions.
- **Each scope needs its own decision.** A request for a scope you haven't decided on fails with `needs-consent`. The panel shows a request above the extension's results. Use <kbd>↩</kbd> to take the action shown or <kbd>⌘K</kbd> to deny the request.
- **Requests end with their call.** A request still running when its call ends, by returning, failing, being cancelled or timing out, prompts for nothing, stores nothing and runs nothing, and any prompt the extension never saw is withdrawn.
- **Check the source when asked to turn an extension on again.** If its [source identity](./extension-distribution.md#the-installed-extensions-list) or Dupin's sandbox policy changes, local approval to run and grants expire. Explicit denials and the off switch stay in force. Existing approvals without this information need a one-off review. Recheck access to stored data before allowing it again.
- **[Block This Build](./extension-distribution.md#blocking-a-build-on-this-mac)** stops a specific build and remembers the decision across reinstalls on this Mac. Use the switch to turn off the whole extension instead.
- **Updates can ask again.** A change to `package.json` or any module creates a new revision. It needs fresh approval for commands, scripts, HTTP, local data it can share over HTTP and any wider scope. Other grants carry over within the new limits. Dupin forgets grants for removed scopes and keeps revocations.

</details>

<details>
<summary>Answering in the panel</summary>

| Row                                                                | <kbd>↩</kbd>        | <kbd>⌘↩</kbd>     | <kbd>⌘K</kbd> also lists |
| ------------------------------------------------------------------ | ------------------- | ----------------- | ------------------------ |
| **Turn on _Name_?**                                                | **Turn On**         | **Open Settings** |                          |
| **Allow _Name_ to …?**                                             | **Allow**           | **Open Settings** | **Deny**                 |
| **Review …** or a file or folder you need to pick                  | **Open Settings**   |                   | **Deny**                 |
| **Allow _Name_ to …?**, when macOS hasn't allowed Dupin the access | **Request Access**  | **Open Settings** | **Deny**                 |
| **_Name_ failed**                                                  | **Open Settings**   |                   |                          |
| **_Name_ failed**, when its access changed while it ran            | nothing; type again |                   |                          |

**Deny** is never on <kbd>↩</kbd> or <kbd>⌘↩</kbd>, since it revokes the scope until you allow it in Settings. While the keyword shows a question for an extension, its **failed** row is hidden; the failure is still logged.

</details>

<details>
<summary>Allowing, denying and revoking</summary>

Settings → Extensions marks an extension with a pending request as **Waiting**. Open it to see each request and every declared scope. Choosing **Allow** or **Turn On** in the panel repeats the search. Turn an extension on before granting access. Turning it off cancels outstanding requests. After allowing a request in Settings, use the extension again. A [keyboard shortcut](./hotkeys.md#notes) can resume its row if you grant access within two minutes of pressing it. **Deny** cancels the waiting shortcut and revokes that scope until you allow it in Settings.

- **Commands and scripts** run with your full user access. Check the program, arguments and when it can run before allowing it. If the extension leaves the program, file or folder up to you, pick it here.
- **Data sharing** appears for every HTTP destination. An extension can send the text you enter after its keyword, submitted form values and extension preferences without requesting another permission. The `query` scope controls access to search text in a filter. It does not guard an extension's own keyword. Review each destination, the methods it accepts and when each can run.
- **Other permissions** can add data to that list. For example, granting storage as well as HTTP lets an extension send saved records to a permitted site. You can allow one without the other.

Background commands and GET or HEAD requests can run without a separate action. This can happen as you type or, with clipboard watching allowed, when you copy something while the panel is closed.

Local data includes saved and synced records, command or script output, files and folders, clipboard contents, calendars, contacts, reminders, the app or document in use, window titles, menu commands, window and device information, running apps, search results and search text. Dupin checks each operation. The warning describes possible flows. Dupin does not track which values an extension sends.

Revoking a scope or turning an extension off takes effect immediately: any in-flight request finishes, but its result and the query's rows are dropped, and re-allowing the scope doesn't bring them back.

</details>

<details>
<summary>What needs an action you chose</summary>

While you type, an extension may use allowed read capabilities: GET and HEAD, files, the dictionary, the calculator, calendars, reminders, contacts, the displays and focused window, window titles and menu commands you search for, the app and file you were using, its `storage` (including writes) and any program whose profile you allowed to run in the background. Any other HTTP method, any other program or script, reading, writing or pasting from the clipboard, moving or focusing a window, running a menu command, completing a reminder and changing your snippets all require an action you chose. Dupin, not the extension, determines whether a call comes from a query, an event or a user-chosen action.

</details>

<details>
<summary>macOS access</summary>

Calendars, reminders, contacts, reading or watching the clipboard, pasting, windows and Bluetooth devices also need macOS access. Dupin never asks macOS on its own: not at startup, on opening Settings, on reload or while an extension runs. Turning on a bundled extension that ships off enables its feature and asks for the macOS access its grants need; turning on any other extension never asks. A request that needs macOS access fails with `needs-consent` and `permission` set, and **Request Access** in the panel or Settings asks macOS once.

</details>

## Inspecting permission checks

With Dupin running, use `dupin ext trace start weather` to start an empty trace for the package named `weather`. A name that no loaded package has is an error and leaves a running trace as it was. A bundled package's name starts with `bundled:`. Use the extension, then run `dupin ext trace show`, which gives the traced `package` with its events. Run `dupin ext trace stop` to stop recording and erase the trace.

The launcher keeps the latest 128 checks in memory until you stop, start another trace or quit. Each event gives the time in Unix milliseconds, the capability and the broker decision (`allowed`, `denied` or `needs_consent`). A denied event also gives the [error code](#errors) as `code`. An allowed check means the broker issued a permit. The operation may still fail or be cancelled. One action can trigger several checks.

An empty trace doesn't mean the extension made no request. Turn the package on first, as one that is off doesn't run. A call with malformed arguments, or one dropped because the package's access changed, fails before the check and isn't recorded. Neither are checks that Dupin makes for itself, such as when it draws an image in a row.

Events omit package and scope names, destinations, paths, arguments and content. For example, all HTTP GET checks appear as `http:GET`. The trace starts off and is never saved or synced.

## Errors

A failed request rejects with a `DupinError` whose `code` the extension can branch on, such as `needs-consent`, `needs-activation` or `out-of-scope`.

```js
if (error instanceof DupinError && error.code === 'needs-consent')
	return { type: 'toast', text: `Allow ${error.description} first` };
```

<details>
<summary>Every code, and an example</summary>

`scope`, `description` and `permission` identify what consent is missing.

```js
import { clipboard, DupinError } from 'dupin';

export const actions = {
	async paste() {
		try {
			return { type: 'toast', text: (await clipboard.readText()) ?? 'Nothing to paste' };
		} catch (error) {
			if (error instanceof DupinError && error.code === 'needs-consent') {
				return { type: 'toast', text: `Allow ${error.description} first` };
			}
			throw error;
		}
	},
};
```

| `code`             | Meaning                                                                                                                                |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| `needs-consent`    | The scope needs your approval, the revision needs a fresh review, or macOS hasn't been asked. Dupin shows the request.                 |
| `needs-activation` | Only an action you chose may do this.                                                                                                  |
| `disabled`         | The extension is off.                                                                                                                  |
| `revoked`          | You revoked the scope, or its access changed while the request ran and the result was dropped.                                         |
| `denied`           | Your declared configuration denies the scope.                                                                                          |
| `os-denied`        | macOS denied or restricts the access; it changes in System Settings → Privacy & Security.                                              |
| `undeclared`       | The package doesn't declare the scope, such as an origin it didn't list.                                                               |
| `out-of-scope`     | The request goes beyond the declaration: another method, a files access, a wider calendar window, or a window frame off every display. |
| `quota-exceeded`   | A storage write would exceed the declared quota.                                                                                       |
| `invalid`          | An argument is malformed or out of range.                                                                                              |
| `too-many-calls`   | More than 16 requests are in flight at once, or a single call made more than 256.                                                      |
| `too-large`        | A request or its result exceeds Dupin's limits (2 MiB out, 4 MiB back).                                                                |
| `unavailable`      | No service answers here (such as in `dupin ext run`), or this build doesn't support the capability yet.                                |
| a service's code   | Such as `not-found`, `timeout`, `blocked-address` or `failed`, with the service's message.                                             |

A request counts against its call's deadline: 2 seconds while you type, 30 seconds for an action.

</details>

## HTTP

`"http": [{ "origin": "https://api.github.com", "methods": ["GET"] }]` declares up to 32 HTTPS origins, each with its methods; `http.fetch(url, { method, headers, body })` calls them.

```js
const response = await http.fetch(
	`https://api.github.com/search/repositories?q=${encodeURIComponent(query)}`,
);
```

<details>
<summary>Responses, limits and an example</summary>

`http.fetch` returns a response with `ok`, `status`, `url`, `redirected`, `headers` (lowercase names, without cookies), `truncated`, `text()` and `json()`:

```js
import { http } from 'dupin';

export async function search(query) {
	const response = await http.fetch(
		`https://api.github.com/search/repositories?q=${encodeURIComponent(query)}`,
		{
			headers: { accept: 'application/vnd.github+json' },
		},
	);
	if (!response.ok) throw new Error(`GitHub returned ${response.status}`);
	const { items } = await response.json();
	return items.slice(0, 10).map((repo) => ({ title: repo.full_name, url: repo.html_url }));
}
```

| Limit           | Value                   |
| --------------- | ----------------------- |
| Request headers | 64                      |
| Request body    | 1 MiB                   |
| Response        | 2 MiB, then `truncated` |

Dupin sends no cookies or credentials of its own, connects only to the permitted origin, follows redirects only within that origin, and refuses private and reserved addresses.

</details>

## Files

`"files": { "notes": { "kind": "directory", "access": ["read", "list"] } }` declares named scopes; you pick the file or folder for each when you allow it in Settings, unless the scope specifies it with `path`.

| Function                      | Returns                                             |
| ----------------------------- | --------------------------------------------------- |
| `files.list(scope, path?)`    | Entries with `name`, `kind`, `size` and a `handle`  |
| `files.readText(scope, path)` | The text of a file                                  |
| `files.read(scope, path)`     | The text, its `size` and whether it was `truncated` |
| `files.root(scope)`           | The absolute path of the bound file or folder       |

<details>
<summary>Names, paths and an example</summary>

A files scope's name uses lowercase letters, digits, `-` and `_`. Paths are relative to the scope using `/`; the [files capability](../extension-capabilities.md#files) describes how they are validated.

`"path": "~/src"` names a folder or file (absolute or under your home folder) so allowing the scope binds it there without a picker, and consent displays it: **Allow _Name_ to list the folder ~/src?** Dupin asks before it checks whether a declared location exists. Missing folders and existing ones produce the same request. You may see more requests from an extension that declares several possible locations. `files.root(scope)` requires the scope's grant and returns where it is bound, so the extension can pass paths to Dupin actions like Reveal or to its programs.

The files API hides Dupin's configuration, installed and bundled extensions, and application data even if you allow a parent folder. They are absent from listings. Direct requests return `not-found`. A program or script you separately allow runs with your own user access and can read outside these boundaries.

```js
import { files } from 'dupin';

export async function search(query) {
	const notes = await files.list('notes');
	return notes
		.filter((entry) => entry.kind === 'file' && entry.name.includes(query))
		.map((entry) => ({ title: entry.name }));
}
```

</details>

## Exec

`"exec"` declares named profiles, each an argument template, or `@script:<name>` for one of your [script commands](./scripts.md). `exec.run(profile, inputs)` runs one, only in an action unless the profile declares `background`; you pick the program when you allow it unless the profile specifies it with `program`.

<details>
<summary>Profiles, results and an example</summary>

Each profile's `{input}` placeholders take one line of text. A script requires no picker. `output: true` asks to receive stdout and stderr, and `sshAgent: true` passes your `SSH_AUTH_SOCK` to the program so `ssh` can use your agent's keys (the extension never sees the socket or keys). `exec.run` returns `code`, `signal`, `timedOut` and, when output is allowed, `stdout`, `stderr` and `truncated`. A command times out before the call that launched it does, so a slow command ends with `timedOut` and the call can continue.

| Profile field | Meaning                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `args`        | Required. The argument template.                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `output`      | Requests access to stdout and stderr.                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `program`     | The program's absolute path, such as `/usr/bin/git`. Allowing the profile binds it to that program without a picker, and consent names it. Leave it out for programs installed in different locations on each Mac (such as via Homebrew or Nix) so you pick it when allowing the profile: an app does not inherit your shell `PATH`, and profiles run with `PATH=/usr/bin:/bin:/usr/sbin:/sbin`. The bundled [Repositories](./repo.md) asks for `ghq` this way. |
| `background`  | Lets the profile run while you type, in `items` and in event handlers. The panel offers **Review background execution**.                                                                                                                                                                                                                                                                                                                                        |
| `outputBytes` | With `output`, the maximum bytes received from each stream: 1 byte to 1 MiB (64 KiB by default). Declaring more later prompts again.                                                                                                                                                                                                                                                                                                                            |
| `sshAgent`    | Passes your `SSH_AUTH_SOCK` to the program so `ssh` can use your agent's keys; the extension never sees the socket or keys.                                                                                                                                                                                                                                                                                                                                     |

```js
import { exec } from 'dupin';

export const actions = {
	async status({ path }) {
		const result = await exec.run('git-status', { path });
		return {
			type: 'toast',
			text: result.code === 0 ? result.stdout.trim() || 'Clean' : `git exited ${result.code}`,
		};
	},
};
```

Programs and scripts run with your user permissions and without a shell, as the [exec capability](../extension-capabilities.md#exec) describes. Settings shows the program and each quoted argument in full. Declare `background` only for read-only profiles such as `git status`, since they run without you triggering them. An argument may not contain control or invisible formatting characters, which could hide or reorder what consent displays.

</details>

## Storage

`"storage": { "quotaBytes": 1048576, "retentionDays": 30 }` gives the package an encrypted store of JSON records, each optionally carrying binary blobs (such as an image).

```js
const record = await storage.put({ title: 'Cover' }, { blobs: [thumbnail] });
const { records, next } = await storage.list({ limit: 20 });
```

> [!NOTE]
> Revoking `storage` keeps the data, so allowing it again finds it; `dupin ext remove` deletes it. While there is saved data and `storage` isn't allowed, Settings says that allowing it lets the extension read that data. The panel says so too, unless it sends you to Settings for a review.

With `"sync": true` the package also asks for `storage:sync`, which copies what it stores, encrypted, to your [sync](./sync.md) folder and your other Macs.

<details>
<summary>Syncing it</summary>

A package that declares `"storage": { "quotaBytes": …, "sync": true }` also requests `storage:sync`, shown as "copy what it stores, encrypted, to your sync folder and your other Macs". When granted on a Mac with [sync](./sync.md) enabled, its namespace is sealed under the vault key and syncs (last write per key wins) under a name derived from the package's Git source and name, so the same package on two Macs shares its records.

It is granted separately on each Mac; packages copied from a folder, declared with Nix or bundled have no shared name across Macs and never sync their storage. Revoking it, or turning sync off, keeps what the package stored locally and stops syncing immediately; its files leave the sync folder once the other syncing Macs have taken them over.

</details>

<details>
<summary>Functions and declaration</summary>

It works while you type, in actions and in event handlers once you allow it.

| Function                               | Does                                                                                                                                                           |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `put(data, { blobs, key, evict })`     | Stores a record and returns `{ id, version, createdAt, data, blobs: [{ handle, size }] }`. With `key`, it replaces the record stored under that key.           |
| `get(id)`                              | The record, or `undefined`.                                                                                                                                    |
| `list({ before, limit, oldestFirst })` | Up to `limit` records (50 by default, 200 at most), newest first unless `oldestFirst` is true. Pass `next` as `before` with the same ordering to continue.     |
| `changes(checkpoint)`                  | The changes since a previous read, or `undefined` when a fresh list is needed.                                                                                 |
| `readBlob(handle)`                     | The blob's bytes as a `Uint8Array`, while a record still carries it.                                                                                           |
| `delete(id, { ifVersion })`, `clear()` | Delete one record, or all of them. Pass a record’s `version` as `ifVersion` to leave any replacement intact. A blob goes with the last record that carries it. |
| `usage()`                              | `{ entries, bytes, quotaBytes, retentionDays, checkpoint }`.                                                                                                   |

By default, a write that exceeds the quota fails. To make room for a new record, pass `evict` an ordered list of up to 10,000 record versions. Dupin skips stale and repeated versions and the record being replaced. It checks how much space the remaining candidates would free, counting shared blobs only once their last reference goes. If the write fits, it saves the new record and removes only as many candidates as needed. If it cannot fit, the candidates stay in place.

To keep a list up to date, take the opaque `checkpoint` from `usage()` before reading the first page. `changes(checkpoint)` returns `{ records, removed, entries, checkpoint }`. Drop the IDs in `removed` and any previous rows with the IDs in `records`, then prepend `records` in the order returned. Keep the new checkpoint only when you apply the result. Reading a change leaves it available to other readers.

Dupin remembers the last 200 changes in memory. If the store has reopened, the checkpoint has fallen behind, the changed rows exceed 2 MiB or prepending them would give the wrong order, `changes` returns `undefined`. Start again with `usage()` and `list()`.

| Declaration     | Range        | Meaning                                                                  |
| --------------- | ------------ | ------------------------------------------------------------------------ |
| `quotaBytes`    | Up to 64 MiB | The most the package keeps in all, beside at most 10,000 records.        |
| `retentionDays` | 1–3,650      | Records older than this are deleted; without it they stay until deleted. |
| `sync`          | `true`       | Also asks for `storage:sync`; see Syncing it above.                      |

```js
import { storage } from 'dupin';

const thumbnail = new Uint8Array([0x89, 0x50, 0x4e, 0x47]);
const record = await storage.put({ title: 'Cover' }, { blobs: [thumbnail] });
const { records, next } = await storage.list({ limit: 20 });
const bytes = await storage.readBlob(record.blobs[0].handle);
```

</details>

<details>
<summary>Records and blobs</summary>

- Blobs are typed arrays, `ArrayBuffer`s or the `blob` token of the latest [clipboard change](./extension-api.md#events).
- A `key` is up to 256 bytes. The record stored under it is replaced, keeps its ID and is listed as the newest.
- A `list` page also ends before 2 MiB of JSON. Its `entries` counts all records in the store at the time of the read.
- Record IDs and blob handles are opaque strings. IDs are random, so they don't sort by when the record was stored; `list` provides that order.
- The same blob stored twice is kept once and counts once.
- Writes, reads and deletes all require the grant; none requires an action you chose.

</details>

<details>
<summary>Limits</summary>

A record's JSON and the blobs the extension sends are at most 1 MiB combined, with at most 16 blobs; a larger write fails with `too-large`. A clipboard token can add up to 32 MiB for an image or 1 MiB for text. `readBlob` returns at most 4 MiB. The package keeps up to 10,000 records and `quotaBytes` in total. A `put` that doesn't fit fails with `quota-exceeded` without deleting anything; Dupin checks available space and writes atomically, so concurrent writes can't exceed the quota together. An update that lowers the quota or retention deletes the oldest records that no longer fit.

</details>

<details>
<summary>Where it lives and when it is deleted</summary>

Each package has its own [`dupin-storage`](./storage.md) namespace, named by a hash of its package ID and whether it is bundled, so no package can read another's data, a native feature's data or that of a bundled package it copies. Everything is sealed with the data key in your Keychain.

Revoking `storage` in Settings or the panel stops every request immediately while keeping what the package stored, so allowing it again restores access; Settings → Extensions offers **Delete Data** beside the scope, which clears it from this Mac. `dupin ext remove` deletes the package's data too, asking the running Dupin to do so if it has the data open. Because the namespace follows the package name, running `dupin ext install` for a name that isn't currently installed also deletes any data left behind by an earlier package of that name, and refuses to install if that data can't be deleted.

</details>

## Dictionary

`"dictionary": ["lookup"]` lets `dictionary.lookup(term)` look a term up while you type, in the dictionaries turned on in [Dictionary](./dictionary.md)'s settings. It needs no macOS permission.

<details>
<summary>What a lookup returns</summary>

`dictionary.lookup(term)` takes a term of at most 200 characters and returns up to 8 entries, each as raw dictionary text (`text`), formatted like the bundled Dictionary (`markdown`, ready for an item's `detail`), and as structured data:

```json
{
	"headword": "run",
	"dictionary": null,
	"pronunciation": "rʌn",
	"text": "run | rʌn | verb (runs, running; past ran; past participle run) 1 [no object] move on foot faster than walking: she ran to the station. • (of a machine) operate: the engine runs on diesel. ORIGIN Old English rinnan.",
	"markdown": "### Verb\n\n\\(runs\\, running\\; past ran\\; past participle run\\)\n\n1. \\[no object\\] move on foot faster than walking: *she ran to the station\\.*\n   - \\(of a machine\\) operate: *the engine runs on diesel\\.*\n\n## Origin\n\nOld English rinnan\\.",
	"groups": [
		{
			"partOfSpeech": "Verb",
			"note": "(runs, running; past ran; past participle run)",
			"senses": [
				{
					"definition": "[no object] move on foot faster than walking",
					"examples": ["she ran to the station"],
					"senses": [
						{
							"definition": "(of a machine) operate",
							"examples": ["the engine runs on diesel."],
							"senses": []
						}
					]
				}
			]
		}
	],
	"sections": [{ "title": "Origin", "text": "Old English rinnan." }],
	"truncated": false
}
```

Text the parser doesn't recognize stays in a sense's `definition` or a group's `note` (and in `markdown` as paragraphs), so nothing is lost. An entry keeps up to 16 KiB of `text`, 32 KiB of `markdown`, 32 groups, 64 senses each with 16 examples and one level of sub-senses, and 16 sections, with each structured text field truncated to 4 KiB; `truncated` indicates whether anything was cut. macOS doesn't report which dictionary an entry came from, so `dictionary` is `null`.

</details>

## Calculator

`"calculator": ["evaluate"]` lets an extension evaluate expressions while you type using the same engine as the bundled [Calculator](./calculator.md). It needs no macOS permission and accesses nothing outside Dupin.

```js
const answer = await calculator.evaluate('5 km to mi'); // { result: 'approx. 3.1068559612 mi', … }
```

<details>
<summary>Answers and what it refuses</summary>

```js
const answer = await calculator.evaluate('5 km to mi');
// { result: 'approx. 3.1068559612 mi', number: '3.1068559612',
//   parts: [{ kind: 'ident', text: 'approx. ' }, { kind: 'number', text: '3.1068559612' }, { kind: 'ident', text: ' mi' }] }
```

`calculator.evaluate(expression)` takes up to 512 bytes on one line and responds within 50 ms, returning `null` for anything it can't evaluate. `parts` breaks the answer into ordered pieces: numbers, `ident`s (units and currencies, with their adjacent space) and everything else.

An empty expression, a longer one or one containing a line break or another control character fails with `invalid` before evaluation. It returns `null` for unbalanced brackets or brackets nested more than 18 levels deep, characters other than letters, digits, spaces, `+ - − * × / ÷ ∕ ^ % ! . , _ °`, brackets and `$ € £ ¥ ₺`, an evaluation error or an answer longer than 256 bytes.

</details>

<details>
<summary>Currencies</summary>

While **Currency conversion** is on in Settings → Search, currencies are units too, at the European Central Bank's reference rates, which Dupin downloads itself, and an answer that used one has `exchange`:

| `exchange`                                  | Means                                                                                                 |
| ------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `{ status: 'ok', date, stale, currencies }` | The rates' date, whether Dupin couldn't refresh them in the past 12 hours, and the currencies it has. |
| `{ status: 'unavailable' }`                 | Dupin has no rates yet.                                                                               |
| `{ status: 'missing', currency }`           | The bank doesn't quote that currency.                                                                 |

With either of the last two, `result` was worked out with a placeholder rate and isn't to be shown.

</details>

## Snippets

`"snippets": ["write"]` lets `snippets.save` and `snippets.delete` modify the [snippets](./snippets.md) you store in Dupin, only from an action you chose or a form you submitted. It can't read snippets or touch those in `config.jsonc`.

<details>
<summary>Functions, checks and consent</summary>

A search, view or event handler that tries fails with `needs-activation`.

```js
export const actions = {
	async save(values, ctx) {
		const problems = await snippets.save(values, { replaces: ctx.state?.keyword ?? null });
		if (Object.keys(problems).length > 0) return { type: 'fieldErrors', errors: { ...problems } };
		return { type: 'pop', toast: 'Saved' };
	},
};
```

| Function                                               | Does                                                                                                                                            |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `snippets.save({ keyword, name, text }, { replaces })` | Stores a snippet in place of the stored one keyed `replaces`, or as a new one without it; resolves to what is wrong by field, `{}` once stored. |
| `snippets.delete(keyword)`                             | Deletes a stored snippet and resolves to whether there was one.                                                                                 |

The shipped Snippets package receives the snippets as its preferences; no other package does. The shipped package holds the scope from the start, while any other package, including an edited copy, asks for consent, shown as **add, change and delete the snippets you store in Dupin**.

Dupin validates a snippet exactly as [Snippets](./snippets.md#configuration) describes: a keyword not used by any other snippet (in storage or `config.jsonc`), an optional name, the text, and Dupin's limits. Passing a `replaces` value that matches no stored snippet is rejected on `keyword`, preventing a package from editing a `config.jsonc` snippet as if it were stored. Before validation, a keyword, name or `replaces` over 1 KiB, text over 128 KiB, or a field of the wrong type fails with `invalid`.

</details>

## Calendar

`"calendar": { "access": ["read"], "pastDays": 1, "futureDays": 30 }` lets `calendar.events({ from, to, query, limit, order })` read events within the declared whole days before and after today. It also needs macOS Calendars access, which only **Request Access** asks for.

```js
const events = await calendar.events({ from: now, to: tomorrow });
```

<details>
<summary>Options and an example</summary>

The bundled [Calendar search](./calendar.md) is written this way.

```js
import { calendar } from 'dupin';

export async function search() {
	const now = new Date();
	const tomorrow = new Date(now.getTime() + 864e5);
	const events = await calendar.events({ from: now, to: tomorrow });
	return events.map((event) => ({
		title: event.title,
		subtitle: `${event.start} · ${event.calendar.name}`,
	}));
}
```

| `calendar.events` option | Value                                                                                                                                                                          |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `from`, `to`             | A `Date`, an ISO 8601 string or JavaScript milliseconds; `to` is exclusive. A range wider than the declared days fails with `out-of-scope` rather than being quietly narrowed. |
| `query`                  | Up to 200 characters: returns only events whose title or location contains every word in any order, case-insensitively.                                                        |
| `limit`                  | Up to 500 events (100 by default).                                                                                                                                             |
| `order`                  | Earliest start first, with `limit` keeping the earliest; `order: 'latest'` returns latest first, keeping the latest (useful for past events).                                  |
| `joinable`               | `true` returns only timed events with a `meeting`, ordered closest to `from` first before `limit` applies, replacing `order`.                                                  |

With `query`, a search sends the extension only what matches.

</details>

<details>
<summary>An event</summary>

`start` and `end` are ISO 8601 in UTC:

```json
{
	"id": "7F3C…:1795431600000",
	"title": "Design review",
	"start": "2026-11-24T10:00:00.000Z",
	"end": "2026-11-24T11:00:00.000Z",
	"allDay": false,
	"calendar": { "name": "Work", "color": "#1badf8" },
	"location": "Meeting room",
	"url": null,
	"link": "ical://ekevent/20261124T100000Z/7F3C…?method=show&options=more",
	"meeting": { "provider": "Google Meet", "join": "held://12" },
	"labels": {
		"day": "Tuesday 24 November",
		"time": "10:00 – 11:00",
		"dates": "24 Nov, 10:00 – 11:00"
	}
}
```

- `id` identifies one occurrence of a recurring event.
- `color` is the calendar's colour in sRGB.
- `title` is one line of up to 512 bytes, so it fits a row's `title` as-is; locations and names are truncated to 1 KiB.
- `url` is the event's link, if its calendar has one.
- `link` opens the occurrence in Calendar: pass it as a row's `url` or an [`open` action](./extension-api.md#actions) from the `search` or view that read it. A link not returned by a read in that call, or used in an `items()` catalogue, fails with `invalid-url`.
- `meeting` is the event's video call, or `null`: a Google Meet, Zoom, Microsoft Teams, FaceTime or Webex meeting that Dupin found in the event's URL, location or notes. Neither the notes nor the raw link (which may carry a passcode) reach the extension, and Dupin strips those links from `title`, `url` and `location` before `query` matching: `provider` names the service, and `join` is a [held link](../capability-broker.md#held-links) that an `open` action from the reading `search` can offer for Dupin to open when chosen. Reading meetings is part of `calendar` and requires no extra scope. Only links to those providers' own domains (`meet.google.com`, `zoom.us` and `zoomgov.com`, `teams.microsoft.com`, `teams.microsoft.us` and `teams.live.com`, `facetime.apple.com`, and `webex.com`) are stripped; links to other services, or passcodes written beside a link, remain as stored in the calendar.
- Because the guest has no `Intl`, `labels` formats the event's dates using this Mac's locale and time zone: `day` is the weekday and start date, `time` is only its time (or `All day`) when the event falls within one day and `null` otherwise, and `dates` is the full dates and times, including the year when it isn't the current year.

</details>

## Reminders

`"reminders": { "access": ["read", "complete"], "completedDays": 7 }` lets `reminders.list({ query, completedDays, limit })` read incomplete reminders plus those completed today and in the preceding `completedDays` − 1 days, and lets `reminders.complete(id)` mark one completed from an action you chose. Without `completedDays`, reads omit completed reminders. Both need macOS Reminders access, which only **Request Access** asks for. The [Reminders example](../../examples/extensions/reminders) is written this way.

```js
const open = await reminders.list(); // not yet completed, soonest due first
const found = await reminders.complete(open[0].id); // true, or false when no reminder has that ID
```

<details>
<summary>Options, order and what needs an action</summary>

| `reminders.list` option | Value                                                                                                                                                                   |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `query`                 | Up to 200 characters: returns only reminders whose title or list contains every word in any order, case-insensitively.                                                  |
| `completedDays`         | Includes reminders completed today and in prior days, up to the declared `completedDays`; asking for more fails with `out-of-scope` rather than being quietly narrowed. |
| `limit`                 | At most 500 reminders (also the default).                                                                                                                               |

Incomplete reminders come first, ordered soonest due first, then by priority for ties, then those without a due date; then come completed reminders, most recently completed first. Listing may run while you type. `reminders.complete(id)` requires an action you chose; it resolves to `true` (including if already completed) or `false` when no reminder matches that ID, returning no other details so completing never leaks more than `read` allows. It never modifies a calendar event, regardless of the ID passed.

</details>

<details>
<summary>A reminder</summary>

Dates are ISO 8601 in UTC:

```json
{
	"id": "5E3B9C1A-4F2D-4C1B-9E7A-2B6D8F0C1A3E",
	"title": "Send the invoice",
	"list": { "name": "Work", "color": "#007aff" },
	"due": {
		"at": "2026-11-23T17:00:00.000Z",
		"allDay": false,
		"labels": { "day": "Monday 23 November", "time": "17:00", "date": "23 Nov, 17:00" }
	},
	"priority": "medium",
	"completed": null,
	"link": "x-apple-reminderkit://REMCDReminder/5E3B9C1A-4F2D-4C1B-9E7A-2B6D8F0C1A3E"
}
```

- `id` is this Mac's ID for the reminder, used with `reminders.complete`. A full account sync can change it, so read it again rather than caching it.
- `due` is `null` when there is no due date. A reminder due on a day without a time has `allDay: true`, `at` set to the start of that day and no `time` label.
- `priority` is `high`, `medium`, `low` or `null`, as Reminders shows it. Reminders' flags aren't available to Dupin.
- `color` is the list's colour in sRGB. `title` is one line of up to 512 bytes; list names are truncated to 1 KiB.
- `link` opens the reminder in Reminders: pass it as an [`open` action](./extension-api.md#actions) from the `search` or view that read it. As with calendar event links, a link not returned by a read in that call, or used in an `items()` catalogue, fails with `invalid-url`.
- Because the guest has no `Intl`, `labels` formats the due date using this Mac's locale and time zone: `day` is the weekday and date, `time` is the time or `null`, and `date` is the date and any time, including the year when it isn't the current year.

</details>

## Contacts

`"contacts": ["read"]` lets an extension read your contacts' names, organisations, email addresses and phone numbers with `contacts.list({ after, offset, limit })` and `contacts.get(id)`. It never writes to Contacts. It also needs macOS Contacts access, which only **Request Access**, or turning on the bundled [Contacts](./contacts.md), asks for; until macOS has been asked, reads fail with `needs-consent`.

```js
const { contacts: people, next } = await contacts.list({ limit: 200 });
const person = await contacts.get(people[0].id); // the same contact, or null
```

<details>
<summary>Functions, a contact and its links</summary>

| Function                                  | Returns                                                                                                                                                                                                                          |
| ----------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `contacts.list({ after, offset, limit })` | `{ contacts, next }`: up to `limit` contacts (200 by default, 500 at most) in the order Contacts lists them, starting from the beginning or from the previous page's `next`, plus `next` (`{ after, offset }`) or `null` at end. |
| `contacts.get(id)`                        | The contact with `id`, or `null` when none matches. An `id` that isn't 1–128 bytes of letters, digits, `-`, `_`, `.` and `:` fails with `invalid`.                                                                               |

Contacts are the unified cards Contacts displays, in your sort order. A card with no name, organisation, email address or phone number, or whose identifier can't go in a link, is omitted, and a page stops early once it reaches 256 KiB of text, so it may hold fewer than `limit`; `next` always points to where the next page starts. Each page begins right after the contact named by `next.after`, wherever it currently sits, so contacts syncing in or out mid-pagination don't shift results; if that contact is gone, pagination resumes at its previous offset. A read stops and fails if its call times out.

```json
{
	"id": "410FE041-5C4E-48DA-B4DE-04C15EA3DBAC:ABPerson",
	"name": "Ada Lovelace",
	"organization": "Analytical Engines",
	"emails": [{ "label": "home", "address": "ada@example.com", "url": "mailto:ada@example.com" }],
	"phones": [
		{
			"label": "mobile",
			"number": "+44 20 7946 0000",
			"url": "tel:+442079460000",
			"facetime": "facetime:+442079460000"
		}
	],
	"link": "addressbook://410FE041-5C4E-48DA-B4DE-04C15EA3DBAC:ABPerson"
}
```

- `id` is the contact's identifier, up to 128 bytes, and stays the same while the card does.
- `name` is one line of up to 512 bytes: the full name as Contacts formats it, or, for a card without one, its organisation, first email address or first phone number. `organization` is one line of up to 256 bytes, or `null` when it is used as `name`.
- Each contact has up to 16 `emails` and 16 `phones`. A `label`, such as `home` or `mobile`, is one line of up to 64 bytes localized to this Mac's language, or `null`.
- `url` on an email address is `mailto:` followed by the encoded address, preventing injection of a subject, body or extra recipient. Addresses that aren't plain single addresses (with an `@`, a dot in the domain, no spaces or `,;:<>()[]\"`, and up to 254 bytes) are omitted.
- `url` on a phone number is `tel:` followed by the dialable digits, keeping a leading `+`, dropping separators and trimming everything from an extension or pause (`x`, `ext`, `,`, `;`, `#`, `*`) onward; `facetime` is `facetime:` with the same digits. Numbers containing letters or fewer than 3 digits are omitted.
- `link` opens the contact in Contacts.
- Pass `link`, `url` or `facetime` as a row's `url` or an [`open` action](./extension-api.md#actions) from the `search` or view that read it. A link not returned by a read in that call fails with `invalid-url`, as does one in an `items()` catalogue (which Dupin caches beyond the call that created it): open contact links from a view instead, as the bundled [Contacts](./contacts.md) extension does.
- If you turn off Dupin's Contacts access in System Settings, reads fail with `os-denied`.

</details>

## Windows

`"windows": ["read", "arrange"]` lets an extension read the displays and the focused window (`windows.displays()`, `windows.focused()`) and move it (`windows.setFrame(frame)`). `list` and `focus` let it find open windows and switch to one; `menu` and `press` let it find the front app's menu commands and run one. All need macOS Accessibility access. The [Window Management](./window-management.md), [Window Switcher](../../examples/extensions/window-switcher/) and [Menu Search](../../examples/extensions/menu-search/) examples are written this way.

<details>
<summary>Functions, frames and an example</summary>

Each kind of access is declared separately. `read` and `arrange` act on the focused window of the app that was in front when the panel opened, and Accessibility access is asked for only by **Request Access**, or by turning on a bundled extension that ships off.

```ts
import { windows } from 'dupin';
import type { Actions } from 'dupin';

export const actions: Actions = {
	async leftHalf() {
		const [display] = await windows.displays();
		const { x, y, width, height } = display.visibleFrame;
		await windows.setFrame({ x, y, width: Math.round(width / 2), height });
	},
};
```

| Access    | Function                                    | Does                                                                                                                                                         |
| --------- | ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `read`    | `windows.displays()`                        | Every display, the primary one first, as `{ frame, visibleFrame, scale }`; `visibleFrame` leaves out the menu bar and the Dock, `scale` is pixels per point. |
| `read`    | `windows.focused()`                         | `{ frame, app: { name, bundleId } }`, or `null` when that app has no window or Dupin itself was in front; the displays are read either way.                  |
| `arrange` | `windows.setFrame({ x, y, width, height })` | Moves and resizes that window when you choose an action and resolves to the frame it took, which the app may constrain.                                      |

Frames are in points, in a single coordinate space across all displays: the origin is the primary display's top-left corner and `y` grows downwards. The extension computes where a window goes; Dupin only reads and moves it.

A frame that lies completely off every display fails with `out-of-scope`, and one that isn't finite, starts more than 1,000,000 points from the origin, or isn't above 0 and up to 100,000 points wide and tall fails with `invalid`.

</details>

<details>
<summary>Switching windows and running menu commands</summary>

| Access  | Function            | Does                                                                                                                                               |
| ------- | ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| `list`  | `windows.list()`    | Open standard windows that have a title, leaving out those reduced to the Dock.                                                                    |
| `focus` | `windows.focus(id)` | Brings the chosen window forward. Also needs `list`.                                                                                               |
| `menu`  | `windows.menu()`    | Enabled menu commands of the app that was in front when the panel opened, except the Apple menu's. Some apps fill in a menu only once you open it. |
| `press` | `windows.press(id)` | Runs the chosen command, which can change or delete data in that app. Also needs `menu`.                                                           |

Both searches return `{ choices, truncated }`. Each choice has a `title`, a `subtitle` and an opaque `id`; `truncated` is `true` when Dupin reached its limits before it had read everything, so tell the user when it is. Show both labels unchanged on a text row and give it a single action, so that you can see what Dupin will do:

- For a window, `{ title: 'Focus Window', run: 'focus', data: id }`.
- For a menu command, `{ title: 'Run Command', run: 'press', data: id }`.

In that handler, pass the same `id` to `windows.focus` or `windows.press`. It works once, and only for the row you chose.

Only a search can list choices. A new search, leaving the command, closing the panel or changing the extension's access discards them. A row that changes either label, or has another action, fails with `invalid`. An old choice fails with `not-found`, as does a window or command that has changed since; search again.

</details>

## Context

`"context": ["frontmost", "document"]` lets an extension inspect what you were using when the panel opened: `context.frontmost()` returns the app that was in front, and `context.document()` returns the file its focused window showed. Each is a separate scope, so a package can know you were in your editor without seeing which file you had open.

```js
const app = await context.frontmost(); // { name: "Zed", bundleId: "dev.zed.Zed", pid: 501 } or null
const document = await context.document(); // { path: "/Users/me/dupin/README.md" } or null
```

<details>
<summary>What each returns, and when it is null</summary>

| Access      | Function              | Returns                                                                                                                         |
| ----------- | --------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `frontmost` | `context.frontmost()` | `{ name, bundleId, pid }` of the app in front when the panel opened, or `null` when Dupin itself was; `bundleId` may be `null`. |
| `document`  | `context.document()`  | `{ path }`, the absolute path of the local file that app's focused window showed, or `null`.                                    |

Dupin notes the app as the panel opens, and reads the document the first time a package asks after that, once, so every answer holds until the panel opens again and typing never waits on the other app. Neither needs an action you chose, and neither asks macOS for anything:

- The document is what the app reports through Accessibility, as editors such as TextEdit, Xcode and Preview do. It is `null` for apps that report none (such as a terminal or browser), for anything that isn't a local file, and whenever Dupin doesn't have Accessibility access; Dupin uses that access only if another feature, such as Window Management or Selected text, already has it, and never prompts for it here.
- Text you had selected reaches a package as the query when you open Dupin with the [Selection hotkey](./selected-text.md), so there is no capability for it.

A package can put first what belongs to where you were, such as the project holding the open file:

```js
import { context } from 'dupin';

export async function search() {
	const document = await context.document().catch(() => null);
	return document ? [{ title: document.path.split('/').at(-1), subtitle: document.path }] : [];
}
```

</details>

## Apps

`"apps": ["read", "control"]` lets an extension list running apps and hide, quit or force quit one. Only apps that appear in the Dock are listed, never background apps or Dupin itself, and control requests apply only to listed apps.

```js
const running = await apps.running(); // [{ name: "Safari", bundleId: "com.apple.Safari", pid: 321, path: "/Applications/Safari.app", active: true, hidden: false }, …]
const outcome = await apps.quit({ path: '/Applications/Safari.app' }); // { app, done: true } or null
```

<details>
<summary>What each returns, and what needs an action</summary>

| Access    | Function                                                  | Returns                                                                                                           |
| --------- | --------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `read`    | `apps.running()`                                          | `{ name, bundleId, pid, path, active, hidden }` for each app; `bundleId` and `path` may be `null`.                |
| `control` | `apps.hide(app)`, `apps.quit(app)`, `apps.forceQuit(app)` | `{ app, done }`, or `null` when no listed app matches. `app` is `{ pid }` or `{ path }`, as an app row's path is. |

Listing may run while you type. Hiding and quitting require an action you chose. `quit` asks the app to quit just like the Dock's Quit menu item, and `forceQuit` terminates it like the Force Quit window; Dupin waits up to 2 seconds for it to exit, and `done` is `false` if it hasn't (for example, when an app prompts to save). None of these requires Automation or any other macOS permission. A path may be a link to the bundle, as `/Applications/Safari.app` is.

</details>

## Audio

`"audio": ["read", "control"]` lets an extension list the Mac's sound outputs and inputs and choose the default one, or change an output's volume or mute. Only devices that can be the default are listed, as Sound settings lists them, never hidden ones, and a change reaches only a device the list holds for its direction.

```js
const { outputs, inputs } = await audio.devices(); // { outputs: [{ id: "BuiltInSpeakerDevice", name: "MacBook Pro Speakers", transport: "built-in", default: true, volume: 0.5, muted: false }, …], inputs: […] }
const device = await audio.setDefault({ direction: 'output', id: outputs[1].id }); // the device, now the default
```

<details>
<summary>What each returns, and what needs an action</summary>

| Access    | Function                                                           | Returns                                                                                        |
| --------- | ------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| `read`    | `audio.devices()`                                                  | `{ outputs, inputs }`, each up to 64 `{ id, name, transport, default, volume, muted }`.        |
| `control` | `audio.setDefault({ direction, id })`                              | The device as it is after the change. `direction` is `output` or `input`.                      |
| `control` | `audio.setVolume({ id, volume })`, `audio.setMuted({ id, muted })` | The output as it is after the change, since macOS may round a volume. `volume` is from 0 to 1. |

`id` is the device's CoreAudio UID, which stays the same across launches and reconnections. A Bluetooth device's UID contains its hardware address, so `audio:read` exposes that address to the extension too, without the Bluetooth access `bluetooth:read` needs. `transport` is `built-in`, `bluetooth`, `usb`, `airplay`, `hdmi`, `displayport`, `thunderbolt`, `firewire`, `pci`, `virtual`, `aggregate`, `continuity` (an iPhone via Continuity) or `other`. `volume` and `muted` are `null` for inputs and for outputs without volume control (such as many HDMI displays). `volume` matches the menu bar slider, preserving channel balance.

Listing may run while you type. Choosing a device and changing volume or mute require an action you chose. A device not in the list for that direction (including one that was unplugged) fails with `not-found`, a volume outside 0 to 1 fails with `invalid`, and an output without that control fails with `unsupported`. Neither scope needs macOS access.

## Bluetooth

`"bluetooth": ["read", "connect"]` lets an extension list the Mac's paired Bluetooth devices and connect or disconnect one. Only paired devices are listed, and a request reaches only a device the list holds, so an extension can't pair a new one or reach one nearby. The list comes from IOBluetooth, which holds paired Bluetooth Classic devices, so a Bluetooth Low Energy-only device paired in System Settings may be missing from it.

```js
const devices = await bluetooth.devices(); // [{ name: "AirPods Pro", address: "AA:BB:CC:DD:EE:FF", connected: false, kind: "headphones" }, …]
const outcome = await bluetooth.connect({ address: 'AA:BB:CC:DD:EE:FF' }); // { device, done: true } or null
```

<details>
<summary>What each returns, and what needs an action</summary>

| Access    | Function                                                    | Returns                                                                                                                                                                                                                                                |
| --------- | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `read`    | `bluetooth.devices()`                                       | `{ name, address, connected, kind }` for each device. `name` falls back to the address when unnamed; `kind` is `computer`, `phone`, `headphones`, `speaker`, `audio`, `keyboard`, `mouse`, `trackpad`, `gamepad`, `wearable`, `peripheral` or `other`. |
| `connect` | `bluetooth.connect(device)`, `bluetooth.disconnect(device)` | `{ device, done }`, with `device` reflecting the state after the attempt, or `null` when no paired device matches the address. `device` is `{ address }` or a device returned by `devices()`.                                                          |

Listing may run while you type. Connecting and disconnecting require an action you chose, and `done` is `false` when the device didn't reach the requested state, for example if it is out of range or powered off, or is an iPhone, iPad, Mac or Apple Watch whose Low Energy link macOS keeps open itself. Each call waits up to a few seconds after macOS returns for the device to report as connected or disconnected, since macOS can report the change late. Addresses accept six hex octets in either case separated by `:` or `-`, and are returned upper case with `:`. Both scopes need macOS Bluetooth access, which Dupin prompts for only when you choose **Request Access**.

</details>

## Extensions

`"extensions": ["read", "install", "remove"]` lets an extension do what `dupin ext list`, `search`, `install`, `update`, `sync` and `remove` do. It reaches only the extensions installed with `dupin ext install` (or through this capability), never bundled ones, those Home Manager installed, or the calling extension itself.

```js
const installed = await extensions.list(); // [{ name: "word-count", version: "0.1.0", source: "github:someone/word-count", state: "installed", … }]
const found = await extensions.search('word count'); // { total: 1, incomplete: false, repositories: [{ source: "github:someone/word-count", stars, package, … }] }
const change = await extensions.install('github:someone/word-count'); // { package, changed: true, added: [], removed: [] }
```

<details>
<summary>What each returns, and what needs an action</summary>

| Access    | Function                                                | Returns                                                                                                                                                                                                                                                                                                    |
| --------- | ------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `read`    | `extensions.list()`                                     | `{ name, version, keyword, source, commit, state, requested }` for each package. `state` is `installed`, `missing` when its folder is gone, or `modified` when its files changed since it was installed.                                                                                                   |
| `read`    | `extensions.search(query)`                              | `{ total, incomplete, repositories }`: up to 20 repositories tagged `dupin-extension`, the most starred first, each `{ owner, repo, source, description, stars, pushed, defaultBranch, package, problem }`, with `package` the manifest read from its default branch or `problem` saying why it isn't one. |
| `install` | `extensions.install(source)`, `extensions.update(name)` | `{ package, changed, added, removed }`, with `added` and `removed` the scopes the new version requests that the old one didn't, and the reverse.                                                                                                                                                           |
| `install` | `extensions.sync()`                                     | `{ restored, failed }`: a change for each package restored, and `{ name, message }` for each that couldn't be.                                                                                                                                                                                             |
| `remove`  | `extensions.remove(name)`                               | The package as it was before it was removed.                                                                                                                                                                                                                                                               |

Listing and searching may run while you type, but a search waits on GitHub, so run it from an action, as the [Extension Manager](../../examples/extensions/extension-manager/) does: a query gets 2 seconds and an action 30. Dupin answers a search repeated within 10 minutes from the last one without asking GitHub, lets extensions together ask GitHub 10 times a minute, as GitHub allows without a token, and fails the rest with `rate-limited`, as it does when GitHub refuses. A query is at most 200 bytes, without control characters, or fails with `invalid`. Installing, updating, restoring and removing require an action you chose. Restoring, like `dupin ext sync`, fetches each package whose folder is gone or whose files changed from the commit it was installed from, and leaves the calling extension alone. `source` is `github:owner/repo`, optionally with `@ref`, or an `https://` Git URL; a path or any other URL fails with `invalid`. Installing a package already installed from the same source updates it, and one installed from another source fails. Installing turns nothing on and grants nothing: you still turn it on and allow what it asks for in Settings. A fresh install forgets what an earlier package of that name was allowed and stored, and removing a package forgets its grants and deletes what it stored. A fetch shares the action's 30 seconds and fails with `timeout` once they run out. Updating or removing the calling extension fails with `out-of-scope`, and one not installed fails with `not-found`. No scope needs macOS access.

</details>

## Clipboard

`"clipboard": ["read", "write", "watch", "fulltext", "paste"]` declares each kind of access separately.

| Access     | Allows                                                                           |
| ---------- | -------------------------------------------------------------------------------- |
| `read`     | `clipboard.read()` and `clipboard.readText()`, in an action you chose.           |
| `write`    | `clipboard.writeText(text)` and `clipboard.write(copy)`, in an action you chose. |
| `paste`    | A row's [`paste` action](./extension-api.md#actions).                            |
| `watch`    | [`events.clipboard`](./extension-api.md#events), for each new copy.              |
| `fulltext` | Text past 64 KiB in watched copies. Requires `watch`.                            |

<details>
<summary>What each access does</summary>

| Access     | What it allows                                                                                                                                                                                             |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `read`     | `clipboard.read()` returns the current copy when you choose an action, or `null` when the clipboard is empty or the copy is one Dupin never reads; `clipboard.readText()` returns its text, if it is text. |
| `write`    | `clipboard.writeText(text)` puts up to 1 MiB of text on the clipboard when you choose an action. `clipboard.write(copy)` also takes stored text or image blobs and files a watch handed over.              |
| `paste`    | A row's `paste` action puts its text in the app in front of Dupin when you choose it.                                                                                                                      |
| `watch`    | `events.clipboard` receives each new copy automatically, with text limited to 64 KiB.                                                                                                                      |
| `fulltext` | With `watch`, the handler receives all the text up to `clipboard.max_entry_bytes` (at most 1 MiB). Granting `watch` alone keeps the 64 KiB limit.                                                          |

Reading and watching need macOS to let Dupin paste from other apps without asking (**Always Allow**); pasting needs Accessibility access; writing needs no macOS permission.

- `clipboard.write(copy)` takes `{ type: "text", blob }` for a stored UTF-8 text blob, `{ type: "image", blob }`, a stored PNG, JPEG, TIFF, HEIC, HEIF, GIF, WebP or SVG image by its blob handle, or `{ type: "files", files: [{ path, handle }] }` for files previously delivered by a watch whose handles are still valid; any other file fails with `out-of-scope`.
- For an image, `clipboard.write` checks the format signature (or the SVG root) and the 32 MiB size limit. This is format detection only: it does not decode or prove that the bytes form a valid image. Dupin decodes images when it displays thumbnails; invalid image data may still be copied successfully and then fail to display elsewhere.
- For a paste, Dupin presses ⌘V, which requires macOS Accessibility access; until both are allowed, choosing it copies the text, explains why and leaves the request in the panel and Settings. The extension's code never pastes directly: the action is declarative data, and `clipboard:paste` only authorizes Dupin to carry it out.
- Dupin's clipboard monitor delivers watched changes, so the extension never polls, and reads each copy once regardless of how many watches are active (up to 16 at once). Keeping a history is up to the extension, using its `storage`.

</details>

<details>
<summary>What a copy holds and which copies are skipped</summary>

A copy is read in the one form clipboard history keeps, in this order of preference:

1. `{ "type": "files", "files": [{ "path", "name", "folder", "size", "kind" }] }`
2. `{ "type": "url", "url" }`
3. `{ "type": "text", "text" }`
4. an image converted to PNG and scaled to 4096 pixels on its longest side: `{ "type": "image", "mediaType": "image/png", "width", "height", "data": "<base64>" }`, up to 2 MiB for a read and `clipboard.max_image_bytes` for a watch.

Files are described, never read, and Finder's names for them are never read as text. Like clipboard history, reads and watches skip copies that password managers mark concealed, transient or auto-generated, copies from the [excluded apps](./clipboard.md#configuration) that clipboard history ignores (taking effect on the next copy when changed), and text longer than `max_entry_bytes`; Dupin checks those markers and apps before reading the contents. Which app made a copy is known only if Dupin's clipboard monitor saw it land (from the frontmost app at the time), so whenever any app is excluded, a read returns `null` for a copy made before the clipboard service started or within half a second before the read.

</details>

## Rows and query

`rows` and `query` control what the package's [filters and kind actions](./advanced.md#extensions) may see of rows Dupin found (`rows:app`, `rows:file`, and so on, limited to the declared fields) and of what you type. Kind actions also receive the text or URL of another extension's row where you configure a [handoff](./advanced.md#passing-a-result-to-another-extension). `query` is also what the bundled Calculator sees of the main search.

## Security model

[Extension security](../design/extension-security.md) explains why these checks exist, which risks remain and how to respond to a bad release.

Extension code runs in a sandboxed helper process that can't open files, use the network, connect to other processes or start programs; everything it reaches goes through the capabilities above. Install only extensions you trust.

<details>
<summary>How the extension host is confined</summary>

Dupin never parses, compiles or runs extension code in the main process; erasing TypeScript's types is part of the host's compile step. The extension host is Dupin's own executable run with `--extension-host`. Bundled extensions share one host started on the first query, while every other extension gets a dedicated host so no third-party code runs where another extension's queries do; each package is compiled in a host started for that compile alone.

Before touching any extension code, the host confines itself with a deny-by-default macOS sandbox: it cannot open or list files, use the network, connect to other processes or system services, or start programs. Its resource limits disallow new files, child processes or core dumps. Dupin reads each package's files within the [limits](./extension-api.md#limits) and sends their text over a private socket; the compile host compiles them under the same deadline, limits and watchdog as a query (counted from when it is ready), returns bytecode or a diagnostic and exits. A compile never waits on another extension's query, and a host subverted by one package never compiles another. Dupin keeps the bytecode as opaque bytes, reuses it while the files remain unchanged, and sends it back with every query, so the host never reads the extensions folder and a package can never supply custom bytecode. Dupin validates every answer again before showing it. The host keeps the time zone it starts with, so `Date` reports local time.

The sandbox contains any extension that escapes the engine through a flaw in QuickJS-ng. A host answers each query's requests using the permissions of the extension the query belongs to, which is why extensions from the extensions folder never share a host: each can reach only its own permissions. A host that sends anything Dupin didn't ask for is terminated.

</details>

<details>
<summary>Watchdog</summary>

The engine stops a query that runs past its deadline or is cancelled, but a few built-in operations, such as `indexOf` on very long strings, can't be interrupted, and the engine's heap limit doesn't bound the whole process. Dupin therefore monitors the host from outside. It terminates a host when a compile or query runs 150 ms past its deadline, ignores a cancellation for 150 ms or exceeds its memory allowance, and checks every second that an idle host neither uses CPU nor grows in memory (since only code nobody sent it could). When a host dies, the query becomes a "_Name_ failed" row, and the next query starts a fresh host. Each host runs one query at a time; others wait in a bounded queue, and a query superseded by typing is dropped. The host exits when Dupin quits or after two minutes without queries, and cached bytecode is sent to the next host so restarting doesn't recompile anything.

</details>

<details>
<summary>Other platforms</summary>

The sandbox exists on macOS only. On other platforms, the host refuses to compile or run extensions, and Settings lists each JavaScript extension as failing with `sandbox-unavailable`; Linux needs its own confinement first. The host refuses for the same reason when Dupin itself is already running inside another sandbox.

</details>
