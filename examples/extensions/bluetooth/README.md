# Bluetooth

Lists your Mac's paired Bluetooth devices and connects or disconnects one.

| Keyword   | `bt`                                                                                |
| --------- | ----------------------------------------------------------------------------------- |
| Command   | `bluetooth`                                                                         |
| Installed | No: an example; install it with `dupin ext install ./examples/extensions/bluetooth` |
| API docs  | [Bluetooth](../../../docs/features/extension-permissions.md#bluetooth)              |

## Using it

Type `bt` and <kbd>Space</kbd> to list connected devices first, then the others. Typing a name or a kind, such as `headphones`, finds one.

| Key           | Does                                                          |
| ------------- | ------------------------------------------------------------- |
| <kbd>↩</kbd>  | **Connect** or **Disconnect**, whichever applies.             |
| <kbd>⌘K</kbd> | Also offers **Copy Address** and **Open Bluetooth Settings**. |

Nothing connects or disconnects while you type. Both happen only from the action you choose. Disconnecting a keyboard, mouse, trackpad or other peripheral asks first, so one keystroke can't take away your way to type or point.

Dupin's main search already opens macOS settings panes, including Bluetooth Settings. This package adds the device list and connect and disconnect actions. It has no capability to turn Bluetooth on or off, or to pair or forget a device; use Bluetooth Settings for those. A Bluetooth Low Energy-only device may be missing from the list.

Device names come from macOS. Each name is cleaned before display: control and invisible characters become spaces, and long names are cut to 120 characters. A name that starts with `-` is shown as text and is never passed to a program. Each action uses the device's address, which must be six hex octets. The cleaned name appears in any question and in the toast.

## Permissions

| Scope               | Why                                                          |
| ------------------- | ------------------------------------------------------------ |
| `bluetooth:read`    | The list. It may run while you type.                         |
| `bluetooth:connect` | Connecting and disconnecting; only from an action you chose. |

Both need macOS Bluetooth access.

| Profile    | Runs                                                                  | Why                                    |
| ---------- | --------------------------------------------------------------------- | -------------------------------------- |
| `settings` | `/usr/bin/open x-apple.systempreferences:com.apple.BluetoothSettings` | Only from **Open Bluetooth Settings**. |

The program runs directly, without a shell, with the path and argument written in [`package.json`](./package.json).

## Privacy

The extension receives each paired device's name, hardware address, kind and whether it is connected. A name can identify you, as one such as "Alex's AirPods" does. It declares no storage or network access.

## Test it

```sh
dupin ext test examples/extensions/bluetooth
```

The fixtures hold made-up devices, so nothing on your Mac is read or changed.
