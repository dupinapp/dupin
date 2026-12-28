# Extension API

An extension's module exports the hooks Dupin calls: `search` answers each query, `items` hands Dupin a catalogue that Dupin matches itself, and `actions`, `views` and `events` handle chosen actions, pages the package opens and events Dupin watches on its behalf. [`sdk/dupin.d.ts`](../../sdk/dupin.d.ts) declares the full API.

```js
export function search(query) {
	const input = query.trim();
	if (!input) return [];
	const count = input.split(/\s+/u).length;
	return [{ title: `${count} words`, text: String(count) }];
}
```

| Export               | Dupin calls it                                           | Returns                                                    |
| -------------------- | -------------------------------------------------------- | ---------------------------------------------------------- |
| `search(query, ctx)` | On every keystroke after the keyword                     | [Items](#searchquery-ctx), a list or sections              |
| `items(ctx)`         | On first use, then after `ttl` or `items.invalidate()`   | A [catalogue](#itemsctx) Dupin matches itself              |
| `actions`            | When you choose a `run` action or submit a form          | A toast, `hide`, `paste` or an [effect](#effects-on-pages) |
| `views`              | When a `push` opens a page                               | A [list, detail or form](#views-and-forms)                 |
| `events`             | When something Dupin watches for the package happens     | Nothing; see [Events](#events)                             |
| `filters`            | When [`advanced`](./advanced.md#extensions) composes one | Matches or an order                                        |

The manifest is on [Extension manifest](./extension-manifest.md) and the host services on [Extension capabilities](./extension-permissions.md).

<details>
<summary>search or items</summary>

The module exports `search`, `items` or both; each may be a regular or `async` function. Use `search` for results that must be computed from the query, such as a calculation or a lookup, and `items` for a list such as bookmarks or clipboard history, which Dupin matches as you type using the same matcher and usage ranking as apps without running the package. By default, a package with both lists what `search` computes for the query first, followed by the catalogue's matches.

</details>

## `search(query, ctx)`

`search` receives the text typed after the keyword and returns items. Return `[]` for no results. The frozen context contains `ctx.limit`, the number of rows available, and `ctx.preferences`, this extension's [preferences](./extension-manifest.md#preferences).

| Item field | Meaning                                                    |
| ---------- | ---------------------------------------------------------- |
| `title`    | Required. One line, up to 512 bytes.                       |
| `subtitle` | Up to 2,048 bytes.                                         |
| `url`      | **Open URL** opens it.                                     |
| `text`     | **Copy** copies it, up to 16 KiB.                          |
| `icon`     | An image in the package, or `sf:` and an SF Symbol's name. |
| `detail`   | Shown while the row is selected; see [Details](#details).  |
| `actions`  | More actions; see [Actions](#actions).                     |

<details>
<summary>What it receives and returns</summary>

`search` receives the text typed after the keyword and a frozen `ctx` whose `limit` is the number of rows Dupin will show. It returns an array of items, `{ type: "list", items: [...] }`, or `{ sections: [{ title, items }, ...] }` for items under headings (`type` may be left out). It isn't called before anything is typed unless the manifest sets [`emptyQuery`](./extension-manifest.md).

Enter runs the first action: **Open URL** when the item has a `url`, then **Copy** when it has `text`, then its `actions` in order. → or ⌘K lists them all.

</details>

<details>
<summary>Every item field</summary>

| Item field    | Limit                       | Meaning                                                                                                                                                                                                                               |
| ------------- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `title`       | One line, 512 bytes         | Required.                                                                                                                                                                                                                             |
| `subtitle`    | 2,048 bytes                 |                                                                                                                                                                                                                                       |
| `id`          | 128 bytes                   | Unique among the items. Optional for `search`, where Dupin numbers items without one; required for `items`.                                                                                                                           |
| `url`         | 2,048 bytes                 | An `http`, `https` or `dict://` URL, or, from `search` or a view, a link returned by the same call's [calendar](./extension-permissions.md#calendar) or [contacts](./extension-permissions.md#contacts) reads. **Open URL** opens it. |
| `text`        | 16 KiB                      | **Copy** copies it.                                                                                                                                                                                                                   |
| `icon`        |                             | An image in the package or `sf:` and an SF Symbol's name, such as `sf:star.fill`.                                                                                                                                                     |
| `image`       |                             | A stored image, by its handle, in place of `icon`; see [Images](#images).                                                                                                                                                             |
| `section`     | One line, 128 bytes         | The heading the item is listed under.                                                                                                                                                                                                 |
| `detail`      |                             | `{ image, markdown, metadata }`, shown while the row is selected; see [Details](#details).                                                                                                                                            |
| `actions`     | Eight in all                | More actions, after the ones `url` and `text` add; see [Actions](#actions).                                                                                                                                                           |
| `accessories` | Three                       | At the row's end; see [Accessories](#accessories).                                                                                                                                                                                    |
| `answer`      | One or two lines, 512 bytes | From `search` or a [view](#views-and-forms) only: shown beside the `title` as two values, as a calculation is.                                                                                                                        |

</details>

<details>
<summary>Item rules</summary>

- `icon` is an image in the package relative to `package.json`, such as `assets/repo.png`: a `.png`, `.jpg`, `.jpeg`, `.svg`, `.pdf` or `.icns` file. An `sf:` symbol is drawn in the colour of the row's text; a name macOS has no symbol for draws nothing.
- Items of a list's `sections` receive their section's title as `section`.
- An item without any action is displayed but does nothing; a [`push`](#views-and-forms) action opens one of the package's own views.
- Every value is validated. An unknown field, a value of the wrong type, an empty `text` or a URL with another scheme fails the whole answer with a row naming the item and field.

</details>

### Accessories

Up to three accessories sit at a row's end, each an object with one key:

| Accessory       | Shows                                                                                                                                     |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `{ text }`      | The text as it is: one line of up to 64 bytes.                                                                                            |
| `{ tag }`       | The text as a label in the accent colour: one line of up to 64 bytes.                                                                     |
| `{ freshness }` | How long ago the row's data was read, from milliseconds since the epoch as `Date.now()` gives them: `12 s ago`, `5 min ago`, `2 h ago`.   |
| `{ state }`     | `"offline"`, shown as a red **Offline** label, for a source that can't be reached, or `"stale"`, an orange **Stale** label, for old data. |

<details>
<summary>Freshness and state</summary>

Dupin computes a freshness label each time it draws the row using its own clock, so a row from a cached catalogue shows how old it is now rather than when `items` returned; a timestamp ahead of the clock reads as `0 s ago`. `dupin ext render` and `dupin ext test` use the fixture's clock. The wording and colours belong to Dupin and stay consistent across packages in light and dark mode, so a package reports a row's state rather than styling it directly.

```js
export async function items() {
	const read = Date.now();
	const { ok, services } = await poll();
	return {
		ttl: 10,
		items: services.map((service) => ({
			id: service.name,
			title: service.name,
			accessories: [{ freshness: read }, ...(ok ? [] : [{ state: 'offline' }])],
		})),
	};
}
```

</details>

## `items(ctx)`

`items` returns the whole catalogue, which Dupin caches and matches as you type, ranked by usage just like apps. Every item needs a stable `id` that stays with it as the list changes.

```js
export function items() {
	return {
		ttl: 3600,
		items: [
			{
				id: 'dupin',
				title: 'Dupin',
				keywords: ['launcher'],
				url: 'https://github.com/dupinapp/dupin',
			},
		],
	};
}
```

| Field       | Meaning                                                      |
| ----------- | ------------------------------------------------------------ |
| `ttl`       | Seconds, 1 to 86,400, before Dupin asks again.               |
| `keywords`  | Up to 16 more words that find the item.                      |
| `time`      | When the item is from; the subtitle starts with `5 min ago`. |
| `webSearch` | Makes the item a [web search](#web-searches).                |

<details>
<summary>How the catalogue is listed and ranked</summary>

`items` returns an array of items, or a list with `items` or `sections` just like `search`. It runs on first use, under its keyword, in a dedicated host, so a slow initial read never blocks main-search packages, and runs again only after its `ttl` expires or when an action or event handler invalidates it. When only its `ttl` has passed, Dupin keeps matching the cached rows while refreshing it in the background in a dedicated host, so a slow program never blocks other packages' searches. It adopts the new result unless something invalidated the catalogue in the meantime, so typing never waits for it. While the panel displays the catalogue, Dupin refreshes it each time `ttl` passes without needing a keystroke and re-runs the current query against the new items; once the panel hides or moves on, Dupin waits for the next search that displays it. A catalogue with a short `ttl`, such as running processes every 2 seconds, stays current while you look at it and costs nothing once you don't.

Typing the keyword and Space (such as `bm`) lists the catalogue in its original order, grouped under its sections. Typing more ranks every item by how well its title or keywords match, just as apps are ranked, and puts the items you pick most often for that query first; headings then give way to a single ranked list.

For a fast local index and a slower lookup, export both functions and set `"catalogueFirst": true` in the `dupin` object of `package.json`. For example, return saved bookmarks from `items` and look up other pages in `search`. Dupin shows matching bookmarks before calling `search` and appends the returned pages without moving the bookmarks. Give each page a stable ID. Dupin skips computed rows whose IDs already appear in the displayed catalogue. Dupin keeps at least one place for the lookup, and `ctx.limit` counts the room left plus the bookmarks already shown, up to 50, so return that many: repeats are dropped before the answer is cut to the room left. With only one place, it tries the lookup first. A failed lookup leaves the bookmarks visible. Permission requests already waiting are listed above them, and ones the lookup raises follow them; Dupin holds places for those, so a long catalogue can't push them out. Bookmarks that gave up their place follow the lookup's rows when there is room. If the package's access changes while the lookup runs, Dupin withdraws the bookmarks along with the answer.

Build the index in `items` on first use. Return a `cursor` and a `ttl` to [update it incrementally](#updates), or call `items.invalidate()` from an action or event handler when the source changes. Dupin has no periodic guest job while the panel is closed. An `async` function can await a host service, and a [background execution profile](./extension-permissions.md#exec) lets an approved program run during indexing. Neither schedules a refresh.

Every catalogue item needs an `id` that stays with it as the list changes: Dupin applies updates and remembers which items you pick by `id`, so using a list index would transfer one item's history to whatever takes its place.

</details>

<details>
<summary>List fields and ctx</summary>

| List field | Value                                                                                                                                       |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `ttl`      | Seconds, 1 to 86,400. Dupin refreshes in the background once they pass, as above. Without it, the catalogue stays cached until invalidated. |
| `cursor`   | Up to 256 bytes of the package's choosing, handed back as `ctx.cursor` the next time Dupin asks.                                            |
| `more`     | `true` when this is only the first part: Dupin asks again immediately with `ctx.reason` `"more"` and the cursor, and combines the parts.    |

`ctx` is frozen:

| `ctx` field   | Value                                                                                                                                                       |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cursor`      | The last answer's cursor, or `null` when Dupin holds nothing.                                                                                               |
| `reason`      | `"load"` when Dupin holds no catalogue, `"more"`, `"expired"` after `ttl`, or `"invalidated"` after an action or event handler called `items.invalidate()`. |
| `preferences` | The package's [preferences](./extension-manifest.md#preferences).                                                                                           |

</details>

<details>
<summary>Catalogue item fields</summary>

| Item field  | Value                                                                                                                                        |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `keywords`  | Up to 16 words of up to 64 bytes that also match the item; a match ranks just below the same match on the title, like an app's alias.        |
| `aliases`   | Other names, such as a short code, under the same limits, ranked equally with the title.                                                     |
| `matchText` | Up to 64 KiB of text that [matching words](#matching-words) searches; it is never displayed.                                                 |
| `time`      | Milliseconds since the epoch, as `Date.now()` returns them. The subtitle starts with a relative timestamp computed on draw: `5 min ago · …`. |
| `file`      | An absolute path: the item displays that file's Finder icon and shows as **Unavailable** while the file is missing.                          |
| `webSearch` | Makes the item a [web search](#web-searches).                                                                                                |

An item with `file` shows that file's Finder icon unless it has an `icon` or `image`. While the file is missing, it shows as **Unavailable**, without its icon, image or `needsFile` actions. The item only represents the file visually: Dupin adds none of the actions it offers for files it found itself, such as Open, Move to Trash or sharing via Send to…, since the extension, not Dupin, chose the path.

</details>

<details>
<summary>Parts, sizes and timing</summary>

A single response carries at most 500 items and 1 MiB of text, so larger catalogues arrive in parts using `more`. Dupin accepts as many parts as a full catalogue needs when each ends at its items or its text, 29, and drops the catalogue if more keep coming. Every part, including the first, must arrive within the 2 seconds Dupin gives the requesting search, so pagination adds capacity for more items, not more time.

Dupin keeps each catalogue in memory, up to 10,000 items and 8 MiB of text per catalogue, and 24 MiB across all extensions; past that limit, the least recently used catalogue is dropped and requested again on next use. Reloading the package, including any edit to its files, clears the catalogue. Nothing is written to disk: a catalogue takes one call to rebuild after Dupin starts, and persisting it would leave listed data, such as clipboard history, on disk outside the package's control. A list that must survive a restart belongs in the package's [`storage`](./extension-permissions.md#storage), which `items` reads.

A `text` preference arrives in `ctx.preferences` as a string, including `""` when cleared. Validate it for its intended use, such as a project ID, before passing it to a command. Never request secrets through preferences.

Changing preferences drops the catalogue so the next use rebuilds it with the new values.

</details>

<details>
<summary>What items may use</summary>

`items` accesses host services the same way `search` does. Because it runs while you type rather than from an action you chose, it may only use allowed capabilities that require no user activation (files, GET and HEAD, the dictionary, calendars, contacts, `storage`, whose writes and deletes need no activation either, and programs whose profile is declared `background`). Anything requiring an action you chose, such as reading the clipboard, fails with `needs-activation`. A request that needs consent shows its prompt under the keyword.

A catalogue is tied to the permissions under which it was loaded: revoking a scope or turning the extension off drops it, allowing a scope drops it too, and the next use reloads it from scratch with `reason` `"load"`.

</details>

<details>
<summary>Example with sections</summary>

```js
export function items() {
	return {
		ttl: 3600,
		sections: [
			{
				title: 'Projects',
				items: [
					{
						id: 'dupin',
						title: 'Dupin',
						keywords: ['launcher'],
						url: 'https://github.com/dupinapp/dupin',
					},
				],
			},
		],
	};
}
```

</details>

### Updates

An answer of `{ type: "update", … }` updates the cached catalogue by `id` (`prepend`, `append`, `replace`, `remove`) instead of resending everything.

<details>
<summary>Update fields, example and edge cases</summary>

A long, frequently changing list such as clipboard history never needs to resend everything:

```js
export function items(ctx) {
	if (ctx.reason === 'load') return { items: everything(), cursor: latest() };
	return {
		type: 'update',
		append: since(ctx.cursor),
		remove: forgotten(ctx.cursor),
		cursor: latest(),
	};
}
```

| Update field | Does                                                             |
| ------------ | ---------------------------------------------------------------- |
| `prepend`    | Adds new items before the existing ones, preserving their order. |
| `append`     | Adds new items after the existing ones.                          |
| `replace`    | Replaces the items with those IDs in place.                      |
| `remove`     | Lists IDs to drop.                                               |

An ID not in the catalogue is ignored in `remove`, and a removed ID may be re-added in the same update, so removing and prepending an item moves it to the top. An update that adds an ID already in the catalogue, or replaces one that isn't, is rejected as a whole: Dupin shows the failure, drops the catalogue and reloads it from scratch with `reason` `"load"` and no cursor. Any other `items` failure behaves the same way.

</details>

### Matching words

With `"match": "words"` in the manifest, typing keeps items that contain every typed word, in the catalogue's original order.

<details>
<summary>Details</summary>

Matching is case-insensitive and searches anywhere in an item's title, keywords or `matchText`, highlighting matched words in the title. Picks never reorder a word-matched catalogue, and its items are excluded from usage ranking.

</details>

### The main search

With `"defaultSearch": true` in the manifest, the catalogue also participates in the main search, ranked alongside apps with up to eight rows. The package never sees what you type there.

<details>
<summary>How it is matched and loaded</summary>

Rows are ranked alongside apps using the same matcher and usage ranking; on ties, apps come first, followed by extensions in folder order. A catalogue matched by [words](#matching-words) preserves its original order, so its rows appear after apps instead. Dupin matches the cached catalogue directly, so `search` is never called for main-search queries.

Loading the catalogue from the main search reaches host services just as it does under the keyword, except the main search never prompts for consent: a catalogue that fails to load, for lack of consent or any other reason, stays out of the main search and shows its failure, and any prompt, under its keyword. The main search does not retry a failed catalogue until its permissions change, something invalidates it or its keyword loads it, so it costs no call per keystroke.

</details>

### Web searches

A catalogue item with `webSearch` defines a [web search](./web-searches.md): Dupin fills and opens its URL directly, so typing one never calls into a package.

```js
webSearch: { alias: 'docs', url: 'https://doc.rust-lang.org/std/?search={query}', title: 'Search Rust documentation for {query}' }
```

<details>
<summary>Fields, example and rules</summary>

```js
export function items() {
	return [
		{
			id: 'docs',
			title: 'Search Rust documentation',
			subtitle: 'docs',
			webSearch: {
				alias: 'docs',
				url: 'https://doc.rust-lang.org/std/?search={query}',
				title: 'Search Rust documentation for {query}',
				fallback: 0,
			},
		},
	];
}
```

| `webSearch` | Value                                                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `alias`     | Required. Up to 32 ASCII letters, digits, `_` or `-`, matched case-sensitively. Keywords and earlier items' aliases take precedence. |
| `url`       | Required. An `http` or `https` URL with one `{query}`, or exactly `maps://?q={query}`, which opens Apple Maps.                       |
| `title`     | Required. The row's title once a query is typed: one line with one `{query}`, which the query replaces as typed.                     |
| `fallback`  | Optional, 0 to 1,000. Offered, lowest first, with the query when nothing else matches the main search.                               |

The item takes no `url`, `text` or `actions`. The package's keyword lists every web search, filled with what you type.

- `url` is at most 4,096 bytes, with a host, no credentials and its single `{query}` in its path, query or fragment, which Dupin percent-encodes as UTF-8.
- Only the bundled [Web Search](./web-searches.md) package's web searches (or an unchanged copy's) reach the main search and Send to; any other package's web searches stay under its keyword, and Dupin logs that once.
- In the main search, typing `docs` shows the item first with its `title`, and Tab completes it to `docs` and a space; `docs rust` shows `Search Rust documentation for rust`, and Enter opens the URL in the browser.
- A Maps search needs a query.
- Each such web search is also offered by Send to for text.
- Web searches never count towards usage ranking.

</details>

## Details

An item's `detail` is shown in place of its row while it is selected, as Dictionary's entries are: `{ image, markdown, metadata }`, under the item's title.

<details>
<summary>Detail fields</summary>

| Detail field | Limit      | Value                                                                                                                                                         |
| ------------ | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `image`      |            | A stored image, by its handle, shown large above the metadata; see [Images](#images).                                                                         |
| `markdown`   | 32 KiB     | Headings, paragraphs, bold, italic, lists, inline and fenced code and `http` or `https` links, which Dupin opens when you activate them. Raw HTML stays text. |
| `metadata`   | 12 entries | `{ label, text }`, each one line, `label` up to 64 bytes and `text` up to 512, shown above the Markdown.                                                      |

</details>

## Images

An item's `image` (and its detail's `image`) references a picture by handle rather than raw bytes: either a stored blob's `handle`, or `{ path, handle }` for a file delivered by a [clipboard watch](#events).

<details>
<summary>How images are read and drawn</summary>

A catalogue of thousands of images costs only a few dozen bytes per row. The handle is either:

- a stored blob's `handle`, as [`storage`](./extension-permissions.md#storage) returns it in a record's `blobs` (for example, a clipboard image stored by its token);
- `{ path, handle }`, a file delivered by a clipboard watch along with the `handle` it came with.

In a row, the image fills the icon square while preserving its aspect ratio; in a detail, it is shown up to 200 points high and as wide as the card.

Dupin reads the image from the package's storage namespace when drawing the row, never from another package's: a handle belonging to another package, or a file handle that doesn't match its path, draws nothing. Reading requires the `storage` grant, but a refusal prompts for nothing; the row is simply drawn without its image.

Dupin decodes PNG, TIFF, HEIC, HEIF, JPEG, GIF and WebP with macOS's ImageIO, and renders SVG with a local renderer. GIF images show their first frame. SVG rendering does not load external files or embedded images. System fonts are loaded once, on demand, for SVGs containing text; shape-only SVGs skip the font scan. Other formats, or images that fail to decode, are omitted just like refused ones, and a detail reserves no space for them. Raster images are limited to 64 MiB and 64 megapixels; SVG files are limited to 1 MiB and 20,000 `<` delimiters, then rendered directly at display size. The byte and delimiter limits bound parser work; unusually complex paths can still take longer to render. Dupin scales raster images down on a worker thread. It does so only for visible rows plus a screenful on either side, and for the selected row's detail, keeping a screenful of thumbnails and the last three previews in memory so scrolling a long history reads only what comes into view.

</details>

## Actions

An item's `actions` adds up to eight actions, counting the ones `url` and `text` make. Each has a `title` and one of:

| Action   | Does                                                            |
| -------- | --------------------------------------------------------------- |
| `copy`   | Copies the text.                                                |
| `paste`  | Pastes the text into the app in front of Dupin.                 |
| `open`   | Opens the URL.                                                  |
| `reveal` | Shows the file in Finder.                                       |
| `run`    | Calls `actions[run](data, ctx)` in the package.                 |
| `push`   | Opens one of the package's [views](#views-and-forms) on a page. |

```js
export const actions = {
	async save({ text }) {
		await storage.put(text);
		return { type: 'toast', text: 'Saved' };
	},
};
```

In TypeScript, give each `run` name a JSON payload type. Use the same map on the actions you offer and the handlers you export. Declare the map, and any object type inside it, with `type`, not `interface`: an interface isn't accepted as a JSON object.

```ts
import type { Action, Actions } from 'dupin';

type Payloads = { show: { text: string } };

export function search(query: string) {
	const actions = [
		{ title: 'Show', run: 'show', data: { text: query } },
	] satisfies Action<Payloads>[];
	return [{ title: 'Show query', actions }];
}

export const actions = {
	show(data) {
		if (typeof data?.text !== 'string' || !data.text) throw new Error('Expected text');
		return { type: 'toast', text: data.text };
	},
} satisfies Actions<Payloads>;
```

With strict null checks, you can omit `data` only when the payload accepts `null`, which Dupin passes for missing data. Plain `Action` and `Actions` still accept arbitrary names and JSON. Dupin erases the types, so validate incoming data before using it. The same size and nesting limits apply.

<details>
<summary>Every action and option</summary>

Each action has a one-line `title` of up to 512 bytes and exactly one of:

| Action   | Does                                                                                                                                                                                                                                                                                                                         |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `copy`   | Copies the text, 1 byte to 16 KiB.                                                                                                                                                                                                                                                                                           |
| `paste`  | Pastes the text, 1 byte to 16 KiB, into the app in front of Dupin once the panel closes; needs [`clipboard:paste`](./extension-permissions.md#clipboard).                                                                                                                                                                    |
| `open`   | Opens an `http`, `https` or `dict://` URL, or, from `search` or a view, a link returned by the same call's [calendar](./extension-permissions.md#calendar), [reminders](./extension-permissions.md#reminders) or [contacts](./extension-permissions.md#contacts) reads, such as a calendar event's `link` or `meeting.join`. |
| `reveal` | Reveals the file at the absolute path in Finder without opening it.                                                                                                                                                                                                                                                          |
| `run`    | Calls `actions[run](data, ctx)` in the package.                                                                                                                                                                                                                                                                              |
| `push`   | `{ view, state }`: opens `views[view](ctx)` on a new [page](#views-and-forms) titled with the action's title and holding `state`.                                                                                                                                                                                            |

| Option      | On              | Does                                                                                    |
| ----------- | --------------- | --------------------------------------------------------------------------------------- |
| `data`      | `run`           | Up to 4 KiB of JSON, nested 16 levels deep, passed to the function.                     |
| `alternate` | any             | `true` makes ⌘Enter choose it, for one action of an item.                               |
| `confirm`   | `run`           | A question Dupin asks first, with the action's title as the button and Cancel selected. |
| `needsFile` | `run`           | In a catalogue, `true` omits the action while the item's `file` is missing.             |
| `template`  | `copy`, `paste` | Only for a bundled extension that replaces a built-in; see [Templates](#templates).     |

</details>

<details>
<summary>What a run action receives and returns</summary>

A `run` action keeps the launcher open. Its function receives `data` (`null` when the action has none) and a frozen `ctx` holding `preferences` and, when the action was chosen on one of the package's [pages](#views-and-forms), that page's `query` and `state` (`""` and `null` anywhere else, so a package never sees what is typed in the main search). It may return:

| Return                    | Does                                                                                                      |
| ------------------------- | --------------------------------------------------------------------------------------------------------- |
| nothing                   |                                                                                                           |
| `{ type: "toast", text }` | Shows one line of up to 512 bytes in the panel.                                                           |
| `{ type: "hide" }`        | Hides the panel, as copying does.                                                                         |
| `{ type: "paste" }`       | Hides it and pastes what the action put on the clipboard into the app in front, as a `paste` action does. |
| An effect                 | One of the [effects on pages](#effects-on-pages).                                                         |

Dupin searches the current query again once an action ends, so the change shows at once.

</details>

<details>
<summary>Full example</summary>

```js
import { items as catalogue, storage } from 'dupin';

export async function search(query) {
	const { records } = await storage.list({ limit: 20 });
	return [
		{ title: `Save “${query}”`, actions: [{ title: 'Save', run: 'save', data: { text: query } }] },
		...records.map((note) => ({ title: note.data, text: note.data })),
	];
}

export const actions = {
	async save({ text }) {
		await storage.put(text);
		return { type: 'toast', text: 'Saved' };
	},
	forget(data) {
		forgetEntry(data.id);
		catalogue.invalidate();
	},
};
```

</details>

<details>
<summary>How actions run</summary>

- `run` names one of the package's functions, up to 64 letters, digits, `_` or `$`. Only the extension whose row offered an action runs it, and only own properties of `actions` are handlers, so `toString` names nothing.
- A `run` action runs in a fresh engine like a query, but for up to 30 seconds and in a dedicated host, so a slow action never blocks typing. Only an action you chose may write, send, run a program or touch the clipboard; see [Extension capabilities](./extension-permissions.md#asking-for-more).
- `{ type: "paste" }` works only for a package allowed `clipboard:paste`, and requires macOS Accessibility access.
- Calling `items.invalidate()` from `dupin` inside an action or [event handler](#events) reloads `items` with its cursor and `reason` `"invalidated"`; calling it from `search` or `items` throws.
- A handler that throws, or names an export the package doesn't have, reports its failure as a notice.
- Only a package that [declares](./extension-permissions.md#clipboard) `"clipboard": ["paste"]` and has your permission may use a `paste` action; otherwise Dupin copies the text and explains why.
- A row whose first action pastes, and whose actions make none `alternate`, copies on ⌘Enter via its first `copy` action.
- Any [actions you add to the `text` and `url` kinds](./advanced.md#kind-actions) in config.jsonc follow an item's own actions, on the first text it copies as written and the first URL it opens. They don't count towards the eight-action limit, the package never sees them, and an item's `file` takes none.

</details>

### Templates

A `copy` or `paste` action with `template: true` from a [bundled extension](./extensions.md#bundled-extensions) that replaces a built-in instructs Dupin to fill `{date}`, `{time}`, `{datetime}` and `{clipboard}` when you choose it, just as [snippets](./snippets.md#configuration) do.

<details>
<summary>Placeholders, and why only bundled packages</summary>

Dupin leaves any other braces as written.

| Placeholder   | Becomes                          |
| ------------- | -------------------------------- |
| `{date}`      | `2026-01-31`                     |
| `{time}`      | `09:05`, on a 24-hour clock      |
| `{datetime}`  | Both                             |
| `{clipboard}` | The clipboard's text, or nothing |

Dupin reads the clipboard only for `{clipboard}`, and the package never sees it or the time. That read sees every copy, including those the [clipboard service](./extension-permissions.md#clipboard) hides from packages, as the built-in always did, so any other package's `template` is ignored and its text is copied or pasted as written.

</details>

## Views and forms

A `push` action opens a custom page above the list: the module's `views` export maps each view name to a function that returns a list, a detail or a form. At most eight pages can be open at once.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/extensions/form-dark.png" />
<img alt="The Notes example's New Note form: a required Title, a multi-line Note, a Pinned checkbox and a Label picker, with ⌘↩ Save at the foot." src="../images/extensions/form-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/extensions/notes-dark.webp" />
<img alt="The Notes example: note and Space lists New note; ⌘K and Return open its form, which is filled in with a title, a note, Pinned and a label, and ⌘Return saves it, leaving Groceries in the list." src="../images/extensions/notes-light.webp" width="680" />
</picture>

```js
export const views = {
	async edit(ctx) {
		return {
			type: 'form',
			title: 'Edit Note',
			submit: 'save',
			fields: [{ type: 'text', id: 'title', title: 'Title' }],
		};
	},
};
```

| Key                                               | What it does                                              |
| ------------------------------------------------- | --------------------------------------------------------- |
| <kbd>↩</kbd>                                      | Runs the selected row's first action, or a detail page's. |
| <kbd>Esc</kbd>, or <kbd>⌫</kbd> in an empty field | Closes the page and reselects the row it opened from.     |
| <kbd>Tab</kbd> / <kbd>⇧Tab</kbd>                  | Moves to the next or previous form field.                 |
| <kbd>⌘↩</kbd>                                     | Submits a form.                                           |

[`examples/extensions/notes-js`](../../examples/extensions/notes-js) is a complete notes extension built this way, with fixtures that write, read, edit and delete a note.

<details>
<summary>Every page and form key</summary>

On a page:

| Key                                                                  | What it does                                                           |
| -------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| <kbd>↩</kbd>                                                         | Runs the selected row's first action, or a detail page's first action. |
| <kbd>→</kbd> at the end of the input, <kbd>⌘K</kbd> or <kbd>⌃K</kbd> | Lists the row's actions.                                               |
| <kbd>Esc</kbd>, or <kbd>⌫</kbd> in an empty field                    | Closes the page and reselects the row it opened from.                  |

In a form:

| Key                                               | What it does                                                                        |
| ------------------------------------------------- | ----------------------------------------------------------------------------------- |
| <kbd>Tab</kbd> / <kbd>⇧Tab</kbd>                  | Moves to the next or previous field, wrapping around.                               |
| <kbd>↓</kbd> / <kbd>↑</kbd>                       | The same, except in a multi-line field.                                             |
| <kbd>Space</kbd>                                  | Toggles a checkbox, or moves a select to its next option.                           |
| <kbd>→</kbd> / <kbd>←</kbd>                       | Moves a select to its next or previous option, wrapping around; toggles a checkbox. |
| <kbd>↩</kbd> in a multi-line field                | Starts a new line.                                                                  |
| <kbd>⌘↩</kbd>, or <kbd>↩</kbd> in any other field | Submits.                                                                            |
| <kbd>Esc</kbd>                                    | Cancels and discards drafts.                                                        |

</details>

<details>
<summary>Pages and views</summary>

A `push` action or a `push` effect opens the page. The page's title, shown after the keyword chip, comes from the action's title. Dupin stores each page's `state` (the JSON carried by the push) and passes it back on subsequent calls.

A view receives a frozen `ctx` holding `query` (what is typed on the page), `state` and `preferences`, and returns one of:

| View                                                            | Shows                                                                                                                                     |
| --------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| An array of items, or `{ type: "list", … }`                     | A list, as `search` returns, up to 50 items, which may push further pages. `emptyText` (one line, 256 bytes) shows while empty.           |
| `{ type: "detail", title, markdown, metadata, image, actions }` | The [detail](#details) filling the page under its `title` (one line, 512 bytes), with up to eight `actions`; Enter runs the first.        |
| `{ type: "form", title, fields, submit, submitTitle }`          | A form of 1 to 16 `fields`. `submit` names a key of the module's `actions`; `submitTitle` labels the submit button (`Submit` by default). |

A view runs just like `search`, in the package's resident host, for at most 2 seconds and reruns whenever the page's query or state changes. It may only read, and write its own `storage`, and cannot call `items.invalidate()`. Each call starts from fresh module state, so a page must keep persistent data in its `state` rather than in a module variable.

</details>

<details>
<summary>Form fields and how forms behave</summary>

| Field                                                         | Holds                                                                                                               |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `{ type: "text", id, title, required, default, placeholder }` | One line of up to 1 KiB.                                                                                            |
| `{ type: "textarea", … }`                                     | The same, as several lines of up to 16 KiB in all.                                                                  |
| `{ type: "checkbox", id, title, default }`                    | `true` or `false` (`false` when no `default` is set).                                                               |
| `{ type: "select", id, title, options, default }`             | The `value` of one of 1 to 32 `options`, each `{ value, title }` of up to 128 bytes (defaults to the first option). |

Each field sits beside its `title`, and the query field displays the form's `title` instead. A field's `id` is 1 to 64 letters, digits, `_` or `-`, unique within the form, and its `title` and `placeholder` are one line of up to 128 bytes.

Dupin preserves what is typed into a form while its page is open, including while another page is pushed above it, and keeps it when the view returns the same fields again. Before calling the package, Dupin verifies that each required field contains non-whitespace characters and fits within its size limit, displaying any error under the field. It then calls `actions[submit](values, ctx)`, just like a `run` action, with each field's value keyed by its `id`, and keeps the form open until the action responds; a second submit waits for the first to finish.

</details>

<details>
<summary>Full example: notes</summary>

```js
import { storage } from 'dupin';

export async function search() {
	const { records } = await storage.list();
	return records.map((note) => ({
		id: note.id,
		title: note.data.title,
		accessories: note.data.pinned ? [{ tag: 'Pinned' }] : [],
		actions: [{ title: 'Read', push: { view: 'note', state: { id: note.id } } }],
	}));
}

export const views = {
	async note(ctx) {
		const note = await storage.get(ctx.state.id);
		if (!note) return { type: 'list', items: [], emptyText: 'This note was deleted.' };
		return {
			type: 'detail',
			title: note.data.title,
			markdown: note.data.body,
			actions: [
				{ title: 'Edit', push: { view: 'edit', state: { id: note.id } } },
				{ title: 'Delete', run: 'remove', data: { id: note.id }, confirm: 'Delete this note?' },
			],
		};
	},
	async edit(ctx) {
		const note = await storage.get(ctx.state.id);
		return {
			type: 'form',
			title: 'Edit Note',
			submit: 'save',
			fields: [
				{ type: 'text', id: 'title', title: 'Title', required: true, default: note.data.title },
				{ type: 'textarea', id: 'body', title: 'Note', default: note.data.body },
				{ type: 'checkbox', id: 'pinned', title: 'Pinned', default: note.data.pinned },
			],
		};
	},
};

export const actions = {
	async save(values, ctx) {
		if (values.title.trim() === 'Untitled')
			return { type: 'fieldErrors', errors: { title: 'Name it' } };
		const { data } = await storage.get(ctx.state.id);
		// Storing under the same key replaces the note and keeps its ID.
		await storage.put({ ...values, key: data.key }, { key: data.key });
		return { type: 'pop', toast: 'Saved' };
	},
	async remove({ id }) {
		await storage.delete(id);
		return { type: 'pop', toast: 'Deleted' };
	},
};
```

</details>

### Effects on pages

An action or form submission may return `push`, `pop`, `refresh`, `replaceState` or `fieldErrors` instead of a toast to modify the page it was triggered on, or `enter` to hand off to another command.

<details>
<summary>Effects and edge cases</summary>

| Effect                                        | Does                                                                                                                                             |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `{ type: "push", view, title, state, toast }` | Opens `views[view]` above the page the action was chosen on, titled `title`, or the extension's title without one.                               |
| `{ type: "pop", toast }`                      | Closes that page, as Esc does.                                                                                                                   |
| `{ type: "refresh", toast }`                  | Asks the page's view again, or searches again under the keyword.                                                                                 |
| `{ type: "replaceState", state, toast }`      | Gives the page `state` and asks its view again.                                                                                                  |
| `{ type: "fieldErrors", errors }`             | From a form's submit only: shows each message (one line, 256 bytes) under the field whose `id` keys it, for up to 16 fields, and keeps the form. |
| `{ type: "enter", command, query }`           | Leaves the page for the command `command` names, with `query` (optional, one line of up to 1 KiB) typed after its keyword.                       |

`toast` is optional, one line of up to 512 bytes shown once Dupin has done the rest, and `state` is at most 16 KiB of JSON nested 16 levels deep.

`enter` names a command the same way an [alias](./keywords.md#aliases) or shortcut does, either a built-in's name (such as `calendar` or `dictionary`) or an extension's package name (such as `port`), so it reaches the command regardless of what keyword you assigned it. Entering a command works just like typing its keyword and query: the command searches the query as if you had typed it, and you see it in the input field. Any package may enter its own command, but only a package bundled with Dupin may name another, since that command's package receives the text and a third-party package could otherwise pass on what it read to one allowed to send it elsewhere. A command that isn't enabled, or that the package may not name, fails with a notice explaining why.

```js
export const actions = {
	ports({ pid }) {
		return { type: 'enter', command: 'port', query: String(pid) };
	},
};
```

Each effect applies only if the page the action was triggered on is still on screen, so an action that finishes after you navigated away, or a second action on the same page after the first changed it, does nothing, though a toast still appears. An effect with any other shape, a ninth page, or `fieldErrors` returned outside a form submission fails with a notice and changes nothing.

</details>

## Events

The `events` export receives what Dupin watches for the package. `events.clipboard(change)` gets each new copy while the package is on and holds [`clipboard:watch`](./extension-permissions.md#clipboard):

```js
export const events = {
	async clipboard(change) {
		if (change.type === 'text') await storage.put({ text: change.text });
	},
};
```

<details>
<summary>What a handler receives</summary>

`change` is frozen and shaped like the copy returned by `clipboard.read()`, plus `source`, the name of the app it came from when Dupin knows it. The handler's second argument is a frozen `ctx` holding `preferences`. When a handler calls `items.invalidate()`, Dupin reloads `items` with its cursor and `reason` `"invalidated"`, and if the panel is currently displaying that catalogue under its keyword or in the main search, re-runs the current query so the update appears immediately.

- A watch receives up to 64 KiB of text, with `truncated: true` if a longer copy was cut at a UTF-8 boundary. With the additional `clipboard:fulltext` grant, it receives the whole text up to the user’s `clipboard.max_entry_bytes` limit. Copies over that limit are skipped for every watch.
- For text over 64 KiB delivered in full, `change.blob` is a token for the original UTF-8 bytes and `change.size` is the byte count. Store the token with `storage.put(data, { blobs: [change.blob] })` while handling the change. In an action, `clipboard.write({ type: "text", blob: record.blobs[0].handle })` copies those bytes back.
- An image's PNG stays with Dupin: `change` carries its `width`, `height`, `size` and a `blob` token that `storage.put(data, { blobs: [change.blob] })` can store while the change is the package's latest (up to 32 MiB) without the bytes crossing into the extension.
- Each copied file carries its `folder`, `size` and `kind` (its uniform type), plus, while the package has `storage` access, a `handle` that lets `clipboard.write` put it back. Only Dupin can produce a handle: it is a keyed hash in the package's storage namespace that no record ID can match regardless of the key it is stored under.

</details>

<details>
<summary>How deliveries run</summary>

One delivery runs at a time per package; copies that arrive in the meantime are coalesced to the newest one, so a slow handler never builds up a queue. A handler runs in the background: it may read and use `storage`, but anything requiring an action you chose fails with `needs-activation`. Revoking the scope, turning the extension off or macOS withdrawing access stops deliveries immediately.

</details>

<details>
<summary>Example: a clipboard history</summary>

A history is a catalogue maintained this way: each copy is stored under a `key` representing its content, so copying it again replaces it and moves it to the top, the cursor is the newest record's ID, and `items` prepends only the records listed before that cursor, or resends everything if the cursor is gone or the catalogue expired. [`extensions/clipboard-history`](../../extensions/clipboard-history/main.ts) is Dupin's complete implementation:

```js
import { items as catalogue, storage } from 'dupin';

const row = (record) => ({ id: record.id, title: record.data.text, time: record.data.copiedAt });

export async function items(ctx) {
	const { records } = await storage.list({ limit: 200 });
	const seen = records.findIndex((record) => record.id === ctx.cursor);
	const cursor = records[0]?.id;
	if (ctx.reason !== 'invalidated' || seen < 0) {
		return { items: records.map(row), cursor, ttl: 3600 };
	}
	const fresh = records.slice(0, seen);
	const ids = fresh.map((record) => record.id);
	return { type: 'update', prepend: fresh.map(row), remove: ids, cursor, ttl: 3600 };
}

export const events = {
	async clipboard(change) {
		if (change.type !== 'text') return;
		await storage.put({ text: change.text, copiedAt: Date.now() }, { key: change.text });
		catalogue.invalidate();
	},
};
```

</details>

## What the module can reach

The module is plain modern JavaScript ([QuickJS-ng](https://quickjs-ng.github.io/quickjs/es_features/)) without `Intl`, files, network, processes, timers or a console of its own. Everything else comes from the host module `dupin`, with one object per [capability](./extension-permissions.md).

<details>
<summary>The dupin module and the engine</summary>

The engine supports modules, `async`/`await`, regular expressions, `Date` and `JSON`, but has no `Intl`, files, network, processes, clipboard, timers or console of its own; [imports](./extension-manifest.md#modules-and-typescript) resolve only within the package folder and the host module `dupin`.

| `dupin` export                                                                                                                                | What it is                                                                           |
| --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `apiVersion`                                                                                                                                  | `5`                                                                                  |
| `DupinError`                                                                                                                                  | What a failed request rejects with; see [Errors](./extension-permissions.md#errors). |
| `items`                                                                                                                                       | Its `invalidate()` is called from an action or event handler.                        |
| `http`, `files`, `exec`, `storage`, `clipboard`, `dictionary`, `calculator`, `snippets`, `calendar`, `contacts`, `windows`, `context`, `apps` | One object per capability, whose functions return promises.                          |

Each capability works only for what the package declares and you allow, across `search`, `items`, actions and events alike. Every query, `items` call, view, action and event runs in a fresh engine, so module-level variables never persist between calls; `cursor` tracks where `items` left off, and `storage` holds anything else that must persist. The engine runs in a separate, sandboxed process; see [Security model](./extension-permissions.md#security-model).

</details>

## Limits

A query, `items` load or compile gets 2 seconds and a `run` action gets 30; an answer carries at most 50 items (500 for `items`). A failure becomes a "_Name_ failed" row and never affects Dupin or other extensions.

<details>
<summary>Every limit</summary>

| Limit                                           | Value                                                                                         |
| ----------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Modules (`.js` and `.ts`)                       | 256 and 4 MiB                                                                                 |
| Heap                                            | 16 MiB, or 64 MiB while compiling                                                             |
| Stack                                           | 512 KiB                                                                                       |
| Time per query, `items` load, action or compile | 2 seconds                                                                                     |
| Time per `run` action                           | 30 seconds                                                                                    |
| Promise jobs per call                           | 10,000                                                                                        |
| Items and text in one answer                    | 50 and 256 KiB; for `items`, 500 and 1 MiB                                                    |
| A catalogue                                     | 10,000 items and 8 MiB of text; 24 MiB across all extensions                                  |
| Extensions read                                 | 64 folders                                                                                    |
| Extension host memory                           | 64 MiB plus twice the bytecode, or the compile heap and four times the source while compiling |

</details>

<details>
<summary>Failures</summary>

Typing again cancels the running query. A thrown error, a rejected or never-settling promise, an exceeded limit or an invalid answer becomes a "_Name_ failed" row naming the file, line or field at fault, and <kbd>↩</kbd> on it opens Settings → Extensions; it never affects Dupin or other extensions. While the extension's keyword shows a prompt such as **Turn on _Name_?**, the prompt is shown instead. When Dupin loads or reloads the folder, the extension host compiles every module, so syntax errors, TypeScript that needs a build, or broken imports are reported in Settings with their file and line before the first query.

</details>

<details>
<summary>Cost</summary>

The JavaScript engine ([QuickJS-ng](https://quickjs-ng.github.io/quickjs/) via [`rquickjs`](https://github.com/DelSkayn/rquickjs)) is compiled into Dupin at `-O3`, adding about 1 MiB to the signed app; the extension host is the same executable, so it adds no extra file. The extension host compiles a package to bytecode when Dupin loads the folder, so a query starts a fresh engine from bytecode and pays only for execution. On a Blacksmith M4 runner, a 400-candidate search returning 50 rows took 1.4 ms at the median and 1.8 ms at p95 over 2,000 queries to a running host, bytecode included. Compiling that package (which starts a host for the compile) took 11.7 ms at the median and 12.0 ms at p95; a first query from cached bytecode took 10.3 ms and 12.0 ms. Most of a cold start is the cost of launching Dupin's executable. The host's footprint after the warm queries was about 6.2 MiB. `cargo test --release -p dupin --test extension_host -- --ignored --nocapture` repeats the measurement.

A catalogue costs nothing per keystroke except matching. With the 5,000-item fixture in `scripts/latency/catalogue.extensions`, one run of `./scripts/latency.nu run --only catalogue` on a Blacksmith M4 runner measured keypress-to-results latency at 2.0–2.5 ms median and 3.1 ms p95 under its keyword (of which row matching took 1.0–1.3 ms at p95), and 3.5 ms p95 for the main search with the catalogue included.

</details>
