# Bookmarks

Enable this example and grant **bookmarks** read access to one Chromium JSON file in Settings → Extensions. For example, choose a copy of one of these files.

- Google Chrome — `~/Library/Application Support/Google/Chrome/Default/Bookmarks`
- Brave — `~/Library/Application Support/BraveSoftware/Brave-Browser/Default/Bookmarks`

Type `bm`, a space, and part of a title, address or immediate folder name. Return opens the displayed address in the default browser. A bookmark edit cannot redirect an existing row. A copy stays frozen until you replace it. To stop reading the file, revoke `files:bookmarks`.

A row can hand its address to [URL Router](../url-router/README.md); its README has the handoff configuration. Dupin shows a confirmation preview (abbreviating addresses over 500 characters) and sends the confirmed address to URL Router. URL Router can enter its own search for addresses up to 1,024 bytes; a link of 1,025 to 2,048 bytes still opens with Return, and choosing **Choose browser…** asks you to open it with Return instead.

Dupin matches a keyword-only catalogue locally and refreshes it after 60 seconds while displayed or on next use. The extension requests no directory, network, program or storage access. Titles and URLs appear in Dupin, so avoid files containing sensitive links. An unavailable, denied, malformed or truncated file shows no rows for up to 60 seconds.

Each file is limited to 2 MiB, 32 folder levels and up to 3,000 bookmarks within Dupin’s 8 MiB catalogue limit (which also counts configured `advanced.kinds.url` actions on each row; configuring many custom URL actions on a large long-URL file can still exceed Dupin’s 8 MiB limit). A file that exceeds the extension’s limits shows a notice at the top of the list saying how many bookmarks were left out. The catalogue arrives in parts of up to 500 rows and refreshes after 60 seconds from its first part. Titles and folder names replace control, bidirectional, invisible and default-ignorable characters, including U+2800 and U+3164, with spaces, and an empty title shows the host name without any port. Entries need a usable Chromium GUID or ID; a bad GUID falls back to the ID. Only HTTP(S) addresses with ASCII DNS names and no user information are eligible. IP literals, Punycode and trailing-dot hosts are excluded. HTML exports, Safari plists and Firefox databases are unsupported.

Run `dupin ext test examples/extensions/bookmarks` from the repository root with synthetic files.
