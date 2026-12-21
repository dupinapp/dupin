# Linux (Experimental)

Dupin for Linux is an experimental GTK 4 launcher. GTK selects the display backend automatically for your session, including Wayland or X11 when available. You can search installed applications and launch them with the keyboard. macOS remains the supported platform.

## Download

<div data-platform-download="linux">

- [Download Linux x64](https://github.com/dupinapp/dupin/releases/download/linux-experimental-3be3e18/dupin-linux-x86_64.tar.gz) ([SHA-256](https://github.com/dupinapp/dupin/releases/download/linux-experimental-3be3e18/dupin-linux-x86_64.tar.gz.sha256))
- [Download Linux ARM64](https://github.com/dupinapp/dupin/releases/download/linux-experimental-3be3e18/dupin-linux-aarch64.tar.gz) ([SHA-256](https://github.com/dupinapp/dupin/releases/download/linux-experimental-3be3e18/dupin-linux-aarch64.tar.gz.sha256))

</div>

These [experimental builds](https://github.com/dupinapp/dupin/releases/tag/linux-experimental-3be3e18) target Ubuntu 24.04 with GTK 4. Download the archive and its matching checksum to an empty directory. From that directory, verify and unpack the archive, then start Dupin.

```sh
archive="dupin-linux-$(uname -m).tar.gz"
sha256sum -c "$archive.sha256" &&
  tar -xzf "$archive" &&
  ./dupin-linux
```

Type part of an application name. Use ↑ and ↓ to select it, Enter to open it, or Escape to dismiss the panel.

## Set a keyboard shortcut

In your desktop environment or window manager, bind a shortcut to the absolute path of the `dupin-linux` executable. Try a spare shortcut first so you can keep using your current launcher. For window placement rules, the GTK application ID is `app.dupin.Linux`.

## Find files

Press Space in the empty search field or type `file `, then enter part of a file name. Dupin searches under your home directory and shows each match’s parent folder. Type a path such as `~/Documents/` to browse one folder. Tab enters a selected folder, Enter opens the selection and Ctrl+Enter opens its parent. Press Ctrl+K for actions.

## Build from source

From the repository root, with Rust 1.100, a C toolchain, pkg-config and GTK 4 development files installed, run

```sh
cargo build --locked --release -p dupin-linux
./target/release/dupin-linux --smoke
./target/release/dupin-linux
```

The smoke check uses sample data. It does not open a window or start an application.
