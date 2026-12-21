# Dupin Wayland experiment

A one-shot GTK4 application launcher for Linux. This standalone Cargo workspace uses the checkout's `dupin-core` session and fuzzy catalogue. Dupin's supported app remains macOS-only.

## Build and try

From the repository root, use Rust 1.100, a C toolchain, pkg-config and GTK4 development files with Wayland support. The single build job and disabled dev debug info help limit peak memory when compiling `gtk4`.

```sh
cd experiments/wayland
pkg-config --modversion gtk4
cargo build --locked -j 1
./target/debug/dupin-wayland --smoke
./target/debug/dupin-wayland --search ''
./target/debug/dupin-wayland --search fire
GDK_BACKEND=wayland ./target/debug/dupin-wayland
```

Neither CLI check opens a display or launches anything. `--smoke` checks the real search, selection and open action against three fixtures. It also runs on macOS with `cargo run --locked -- --smoke`, without GTK. On Linux, `--search QUERY` prints matching desktop IDs and names from GIO. Try part of a name from the empty query if Firefox is absent.

Type to filter, use ↑ and ↓ to select, then press Enter to launch. Escape or losing focus closes the panel. With a Japanese IME configured for GTK, try converting text and pressing Enter to commit it. The query should update on commit. Press Enter again to launch.

## Hyprland test alongside Fuzzel

Keep Fuzzel's binding unchanged. In a Hyprland Lua config, use a spare [binding](https://wiki.hypr.land/configuring/core/binds/) and a [window rule](https://wiki.hypr.land/configuring/core/rules/window-rules/) scoped to this app ID. Replace the binary path with your absolute build path.

```lua
hl.window_rule({
    match = { class = "^app[.]dupin[.]Wayland$" },
    float = true,
    center = true,
})
hl.bind("SUPER + ALT + D", hl.dsp.exec_cmd("env GDK_BACKEND=wayland /path/to/dupin/experiments/wayland/target/debug/dupin-wayland"))
```

Reload Hyprland, try the spare shortcut and check that the panel floats in the center. Switch focus to dismiss it, then try Fuzzel's usual shortcut. Remove the test binding and rule when done.

## Limits

This is a regular Wayland window. The compositor controls placement, focus and shortcuts. Each run lists visible GIO applications with desktop IDs and shows at most eight results by display name. GIO launches the selected application directly. Launch errors go to stderr. There is no background service, saved history, file search or extension support.
