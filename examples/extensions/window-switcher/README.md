# Window Switcher

Finds an open window by its title or app and brings it forward.

| Keyword   | `win`                                                                                 |
| --------- | ------------------------------------------------------------------------------------- |
| Command   | `window-switcher`                                                                     |
| Installed | No: an example; [install it](../../../docs/features/extensions.md#example-extensions) |
| User docs | This README                                                                           |

## Using it

Type `win` and <kbd>Space</kbd>, then part of a window's title or its app's name. <kbd>↩</kbd> brings the window forward and closes the panel.

Only standard windows with a title appear. A window reduced to the Dock, or one whose app doesn't publish its windows through Accessibility, is missing. macOS may also leave out windows in other Spaces. With more windows open than Dupin can read at once, the last row says that some are missing. If a window closes or changes its title, search again.

## Permissions

- `windows:list` shows the package the titles and apps of your open windows. A title can name a private document. The package neither saves nor sends them.
- `windows:focus` lets it bring forward the window you choose.

Both need macOS Accessibility access.

## Test it

```sh
dupin ext test examples/extensions/window-switcher
```

The fixture covers waiting for consent and reads no windows. The [E2E suite](../../../docs/development.md#native-e2e-evidence) switches to a fixture app's window.
