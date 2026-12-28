# URL Router

Enable this example, type `route`, a space, and an HTTP(S) address such as `https://example.org/`. Choose Safari, Chrome Default or Chrome Profile 1 and press Enter. This is a manual picker. It does not register a system URL handler, inspect the clipboard or list profiles.

In Settings → Extensions → URL Router, select the package, set **Preferred browsers** to a comma-separated list such as `docs.example.org=chrome-one, example.org=chrome` and press Return to save the text. Use `safari`, `chrome` or `chrome-one`. The first valid rule for the exact host puts that destination first. Case and port do not matter. Rules never include subdomains automatically. Press Enter to open the highlighted choice or choose another destination.

Each destination has its own action-only grant for `/usr/bin/open`. Safari receives the address directly. Chrome receives a fixed profile directory and the address as separate launch arguments via `-n -a` and `--args`. The names are directory names, not account names. Check that the intended Chrome profile exists before granting access. Chrome may create a missing profile. Success means macOS accepted the launch, without confirming the profile or page loaded.

Use an HTTP(S) URL up to 2,048 ASCII characters with a DNS name and no user information. IP literals, hosts with non-ASCII labels and unescaped non-ASCII text are excluded. Avoid sensitive links as URLs appear in the query and process arguments. The extension stores nothing and only the chosen browser navigates.

## Handoff from Bookmarks

A row of [Bookmarks](../bookmarks/README.md) can send its address to URL Router. Add this to `config.jsonc`:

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

On a bookmark, press <kbd>⌘K</kbd> and choose **Choose browser…**. Dupin asks before each send and previews the address that will be sent, abbreviating values over 500 characters. URL Router needs the `url` field of `rows:url` in Settings → Extensions. Dupin passes the confirmed address to `choose`, including addresses over 1,024 bytes; `choose` enforces a 1,024-byte limit before entering its own search, where you choose the browser. The handoff opens no browser by itself.

Only an extension row that opens a URL can send one this way; Dupin's own rows hold no URL. A receiver can only show a message, hide the panel, paste or enter its own command.

Run `dupin ext test examples/extensions/url-router` from the repository root. The fixtures simulate launches.
