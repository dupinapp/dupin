# Dupin Linux (Experimental)

Dupin's supported app is for Apple silicon macOS. The experimental Linux launcher opens a single GTK 4 window and exits when you dismiss it. GTK selects the display backend for your session, including Wayland or X11 when available. It uses the Rust workspace's search session, fuzzy matcher and folder navigation. It has no resident service, persistent history or extension host.

## Build and try

Run these commands from the repository root with Rust 1.100, a C toolchain, pkg-config and GTK 4 development files. On memory-constrained machines, use one build job and omit dependency debug information.

```sh
pkg-config --modversion gtk4
CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked -p dupin-linux -j 1
./target/debug/dupin-linux --help
./target/debug/dupin-linux --search ''
./target/debug/dupin-linux --search fire
./target/debug/dupin-linux --search 'gh rust gtk'
./target/debug/dupin-linux --search "$HOME/"
./target/debug/dupin-linux
./target/debug/dupin-linux open --query 'web Tokyo'
printf 'red\nblue\n' | ./target/debug/dupin-linux pick
```

For a release build, run `cargo build --locked --release -p dupin-linux` and start `target/release/dupin-linux`. Configure placement, focus and global shortcuts in your desktop environment or window manager. The application ID is `app.dupin.Linux`. Update any window rules that still match the earlier `app.dupin.Wayland` ID.

`--search QUERY` prints tab-separated result IDs and titles without opening a display or activating a row. An empty result prints nothing. `pick` displays nonblank UTF-8 lines as data and prints the original choice. Cancellation exits unsuccessfully. Input is limited to 4 MiB, 10,000 lines and 16 KiB per line. NUL is rejected.

## Keyboard

- Type part of an app name or desktop ID. GIO supplies visible applications and opens the selection. A launch error leaves the query and selection available for retry.
- Press ↑/↓ or Ctrl+P/N to select, Enter to open, Ctrl+K or → at the end of the query for actions, and Escape to leave actions or dismiss the panel. Losing focus dismisses it too.
- Type `?` to list keywords. Enter or Tab completes one. Backspace on an empty query backs out of a mode or folder.
- Press Space on an empty query or type `file ` to search by name under your home directory. Type `~/Documents/rep` or an absolute path to filter another folder. Tab browses the selected folder. Start a filter with `.` to include hidden entries. Ctrl+Enter opens the containing folder.
- Type `gh dupin`, `g rust`, `yt piano` or `maps Kyoto`. Use `web` followed by Space for all sites or `help` followed by Space for Dupin links. Only activation opens a URL.

Eight rows fit on a page. App search offers eight results. Folder search and the picker keep up to 200 matches. A nonempty Files query searches recursively on a cancellable worker. It skips hidden directories, `node_modules`, `target`, `Library`, directory symlinks and non-UTF-8 names. Explicit paths and Tab filter just the current folder. It does not index the disk.

## Verify

```sh
cargo fmt -p dupin-linux --check
cargo clippy --locked -p dupin-linux --all-targets -- -D warnings
cargo test --locked -p dupin-linux
cargo run --locked -p dupin-linux -- --smoke
```

The smoke check uses fixture apps, keyword and picker inputs, and a read-only listing of `/`. It opens no window, browser or application. It also runs on macOS, where GTK is excluded. Linux tests exercise the headless GIO search command.

Run these checks in both Wayland and X11 sessions on x86_64 and aarch64. Leave `GDK_BACKEND` unset to test automatic selection.

1. With a Japanese IME active, convert text, move through candidates, cancel and commit. Only a separate Enter after commit should open a row.
2. With a screen reader, check the input label, active option, empty state and launch error. With a missing handler, verify that a failed open leaves the row selected.
3. Browse a folder, type quickly and press Enter during a pending search. An old row must never open. Check Backspace and Tab across multiple levels.
4. Try a picker value such as `/tmp` or `gh rust`. Enter prints it literally. Escape prints nothing.

## Optional example for Hyprland

Keep Fuzzel's binding unchanged. In a Hyprland Lua config, use a spare [binding](https://wiki.hypr.land/configuring/core/binds/) and a [window rule](https://wiki.hypr.land/configuring/core/rules/window-rules/) scoped to this app ID. Replace the binary path with your absolute build path.

```lua
hl.window_rule({
    match = { class = "^app[.]dupin[.]Linux$" },
    float = true,
    center = true,
})
hl.bind("SUPER + ALT + D", hl.dsp.exec_cmd("/path/to/dupin/target/debug/dupin-linux"))
```

Reload Hyprland, try the spare shortcut and check that the panel floats in the center. Switch focus to dismiss it, then try Fuzzel's usual shortcut. Remove the test binding and rule when done.

## Linux coverage and priorities

This inventory follows [the feature guides](../../docs/features). The priorities are proposed implementation order. Partial support means only the listed behavior is available. Desktop integration still needs Linux runtime verification.

| Priority | Feature guides                                                                                                              | Linux status and next step                                                                                                                                                   |
| -------- | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1        | `apps`, `keywords`                                                                                                          | Partial. GIO discovery, fuzzy search, keyword list, completion and help links. Verify launch handling and IME on both architectures, then add aliases and history.           |
| 1        | `folder-browsing`, `files`, `file-actions`                                                                                  | Partial. Recursive home search, local name filtering, path navigation, open, browse and open parent. Indexed name/content search, qualifiers and file mutations remain open. |
| 1        | `cli`, `selected-text`                                                                                                      | Partial. Headless search, prefilled query and line picker. No automatic selection capture, structured picker or resident control socket.                                     |
| 1        | `web-searches`, `maps`                                                                                                      | Partial. Built-in sites and Apple Maps in the browser. Custom templates and fallbacks remain open.                                                                           |
| 1        | `hotkeys`, `appearance`                                                                                                     | Partial. Desktop shortcut and GTK styling. No shortcut registration or user themes.                                                                                          |
| 2        | `settings`, `advanced`, `permissions`                                                                                       | Pending. Define Linux settings, available providers and portal permissions before exposing configuration.                                                                    |
| 2        | `storage`, `recent-items`, `sync`                                                                                           | Pending. Establish encrypted storage and key management before retaining selections or enabling sync.                                                                        |
| 2        | `extensions`, `extension-manifest`, `extension-api`, `extension-permissions`, `extension-testing`, `extension-distribution` | Pending. Port the isolated host and capability broker, then fixtures and package management.                                                                                 |
| 3        | `calculator`, `emoji`, `dictionary`, `calendar`, `contacts`                                                                 | Pending. Start with offline extensions, then add Linux data providers with permission checks.                                                                                |
| 3        | `clipboard`, `snippets`, `snapshots`, `send-to`                                                                             | Pending. Require storage, clipboard access, durable windows or desktop sharing support.                                                                                      |
| 3        | `scripts`, `mcp`, `system-commands`, `running-apps`                                                                         | Pending. Define process isolation, control transport and desktop-specific actions.                                                                                           |
| 4        | `ports`, `processes`, `repo`, `window-management`                                                                           | Pending. Keep example extensions separate from the launcher. Window control depends on the desktop environment or window manager.                                            |
| 4        | `shaders`, `telemetry`, `updates`                                                                                           | Pending. Rendering, reporting and automatic updates need separate platform and release decisions.                                                                            |
