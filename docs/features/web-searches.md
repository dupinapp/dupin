# Web searches

Type a keyword and a query to open a search on Google, GitHub, YouTube or any site you configure.

## Open it

- A keyword, <kbd>Space</kbd> and a query: `g rust lifetimes`, `gh dupin`, `yt piano`.
- `web` <kbd>Space</kbd> and a query: list every web search for it.

## What you see

- The search as the first result, alongside any matching apps.
- A globe and the search's keyword as a tag on each web search row.
- A row for the search as soon as you type its keyword or prefix, such as `y` ([Keywords](./keywords.md)).

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/web-searches/alias-dark.png" />
<img alt="The panel with “gh dupin” typed: one row, Search GitHub for dupin, tagged with its gh keyword." src="../images/web-searches/alias-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/web-searches/every-search-dark.png" />
<img alt="Every web search listed under a Web Search chip for “rust”: Google, GitHub, Apple Maps and YouTube, each with its keyword." src="../images/web-searches/every-search-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/web-searches/clip-dark.webp" />
<img alt="Typing gh, Space and dupin offers a GitHub search for dupin; ⌘A and ? lists every web search with its keyword." src="../images/web-searches/clip-light.webp" width="680" />
</picture>

## What you can do

| Key / action                       | What it does                                                            |
| ---------------------------------- | ----------------------------------------------------------------------- |
| <kbd>↩</kbd>                       | Open the search in the default browser                                  |
| <kbd>⇥</kbd> on a keyword-only row | Add a space, ready to type the query                                    |
| **Send to…** on selected text      | Offer each configured web search for the text ([Send to](./send-to.md)) |

Other keys: [Keys](../usage.md#keys).

## Notes

- Typing a query sends no network request. Dupin encodes the query into the URL when it builds the result and opens the browser or Maps only on activation.
- Web results do not count towards usage ranking. Query recall behaves the same as for other app-mode searches.
- A custom `web_searches` object replaces the defaults, so add the `maps` entry below to keep [Apple Maps](./maps.md).
- Turning off the **Web Search** extension in Settings → Extensions turns every web search off.

## Configuration

```jsonc
{
	"web_fallbacks": ["gh"],
	"web_searches": {
		"gh": {
			"name": "GitHub",
			"url": "https://github.com/search?q={query}",
		},
		"maps": {
			"name": "Apple Maps",
			"url": "maps://?q={query}",
		},
		"docs": {
			"name": "Rust documentation",
			"url": "https://doc.rust-lang.org/std/?search={query}",
		},
	},
}
```

| Key                      | Default                                                          | Meaning                                                                                                                                                  |
| ------------------------ | ---------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `web_searches.<keyword>` | `g` (Google), `gh` (GitHub), `maps` (Apple Maps), `yt` (YouTube) | A web search: a display `name` and a `url` template with one `{query}`. An explicit object replaces the defaults; `"web_searches": {}` disables them all |
| `web_fallbacks`          | `[]`                                                             | Keywords, in display order (up to 20), shown only when app-mode providers finish without a match                                                         |

An [alias](./keywords.md#aliases) such as `"goo": "web:g"` gives a web search another keyword. File and Dictionary modes keep their own providers.

<details>
<summary>URL templates</summary>

Each entry has a display name and an HTTP or HTTPS URL template with exactly one `{query}` placeholder in its path, query or fragment. The exact template `maps://?q={query}` opens Apple Maps directly. Dupin percent-encodes the text as UTF-8. Templates cannot contain credentials or place `{query}` in the origin, and display names cannot contain `{query}`.

</details>

<details>
<summary>Keyword rules</summary>

Keywords can contain up to 32 ASCII letters, digits, underscores or hyphens, and are case-sensitive.

`in`, configured Dictionary aliases and snippet aliases (such as the default `snip`) take precedence over web searches, and web searches take precedence over extension keywords ([who gets a keyword](./keywords.md#who-gets-a-keyword)). `cal` and `clip` also take precedence when Calendar search and clipboard history are enabled, respectively.

Invalid or conflicting web searches (including defaults), as well as fallbacks referencing a missing keyword, are skipped with a notice while valid entries continue to work. Changes apply live to the active search; reloading the configuration never opens a browser.

</details>

<details>
<summary>How it works</summary>

Web searches are provided by the bundled **Web Search** extension, [`extensions/web-search`](../../extensions/web-search), which declares them as [web search items](./extension-api.md#web-searches). Dupin matches keywords and fills in the URL directly, so typing never waits on the extension. If another command (such as a Dictionary or snippet alias or a `web` entry in `web_searches`) claims the `web` keyword, Settings notes the conflict and only typing `web` to list every search stops working.

Run `dupin ext eject web-search` to copy it into the extensions folder. An unchanged copy behaves like the bundled package. Once modified, it is treated as a third-party extension: it no longer receives `web_searches` or `web_fallbacks` from `config.jsonc`, and its web searches appear only under the `web` keyword. Only the bundled package (or an unchanged copy) can add aliases and fallbacks to the main search and searches to Send to, so no other extension can put a search there that receives what you type.

</details>
