# Browser Tabs

Install with `dupin ext install ./examples/extensions/browser-tabs`. Type `tabs ` to search normal Google Chrome tabs. To include Brave, set **Browsers** to `chrome, brave` in Settings → Extensions. To search only Brave, set it to `brave`. Leave a browser out to avoid asking for its grants. Each browser needs separate listing and focus grants. macOS may also request Automation permission.

Search by title, address or browser name. For example, `tabs brave docs` narrows the list to Brave tabs matching “docs”. Enter switches to the selected tab. If a browser is unavailable, denies access or cannot report a normal window, its tabs are omitted. There is no fallback to window titles or browser history.

## What Dupin reads

Review the four fixed JavaScript for Automation programs in the [manifest](./package.json) before enabling this example. Each runs through `/usr/bin/osascript` outside the extension sandbox. The `chrome-tabs` and `brave-tabs` profiles allow background reads so that an open tab search can refresh without another keystroke. The separate `chrome-focus` and `brave-focus` profiles require activation. Leave the corresponding profile unapproved to deny that operation.

Dupin matches a keyword-only catalogue locally. It refreshes after five seconds while displayed or on next use. The extension writes no index. Each fixed automation command targets one bundle ID, checks that the browser is running and reads tabs only after checking window mode. It runs no page code. All normal profiles in the browser are in scope. Titles and URLs can contain sensitive data and appear in the listing reply and catalogue. Queries stay in Dupin.

The listing limit is 256 KiB per browser. A truncated listing is discarded. Up to 250 rows per browser fit within a separate catalogue size budget. Only HTTP(S) addresses with ASCII DNS names and no user information are eligible. IP literals, non-ASCII hosts, Punycode and unescaped non-ASCII text are excluded.

## How selection works

The focus command takes window and tab IDs and a SHA-256 digest of the address. The URL stays out of process arguments. The digest supports equality checks and does not conceal predictable addresses. The command checks normal mode, resolves the current tab position and verifies identity and address before switching and again before bringing the window forward. A stale result requests a fresh catalogue. Browser automation cannot make selection atomic, so concurrent tab moves can still race the switch.

Run `dupin ext test examples/extensions/browser-tabs` from the repository root. The fixtures simulate replies. Both integrations require the Chromium scripting dictionary including window mode and tab IDs. Compatibility with installed browser versions needs a separate live check.
