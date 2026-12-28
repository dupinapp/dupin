# Menu Search

Finds a menu command in the app you came from and runs it.

| Keyword   | `menu`                                                                                |
| --------- | ------------------------------------------------------------------------------------- |
| Command   | `menu-search`                                                                         |
| Installed | No: an example; [install it](../../../docs/features/extensions.md#example-extensions) |
| User docs | This README                                                                           |

## Using it

Open Dupin over an app, type `menu` and <kbd>Space</kbd>, then part of a command or of the menu that holds it. Check the path under the command before pressing <kbd>↩</kbd>: the app runs it at once, and it may change or close a document.

Disabled commands, and menus the app doesn't publish through Accessibility, are missing. So is the Apple menu, with Restart, Shut Down and Force Quit. The alternates a menu shows while you hold <kbd>⌥</kbd> are listed as commands of their own. If the app has more commands than Dupin can read at once, the last row says that some are missing. If a command changes or goes away, search again.

## Permissions

- `windows:menu` shows the package the menu commands of the app that was in front when the panel opened. They can include the names of recent files. The package neither saves nor sends them.
- `windows:press` lets it run the command you choose. That can be any enabled command in the app's own menus, such as Finder's Empty Trash, even with System Command Automation off.

Both need macOS Accessibility access.

## Test it

```sh
dupin ext test examples/extensions/menu-search
```

The fixture covers waiting for consent and reads no menus. The [E2E suite](../../../docs/development.md#native-e2e-evidence) runs a fixture app's command.
