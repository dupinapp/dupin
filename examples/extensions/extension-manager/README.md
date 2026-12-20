# Extensions

Lists the extensions `dupin ext install` installs, updates one, removes one, and installs one from a typed GitHub source.

| Keyword   | `ext`                                                                                     |
| --------- | ----------------------------------------------------------------------------------------- |
| Command   | `ext`                                                                                     |
| Installed | No: an example; install it with `dupin ext install examples/extensions/extension-manager` |
| API docs  | [Extensions](../../../docs/features/extension-permissions.md#extensions)                  |

## How it's built

The smallest example of `extensions`.

- **`search(query)`** with `emptyQuery`: reads the installed extensions and lists them, at most 50, narrowed by name or keyword. A query that starts with `github:` or `https://` offers to install that source instead, unless it is already installed, in which case its row is listed. Each row shows the version, the keyword and, when so, that its folder is gone or its files changed since it was installed.
- **Actions:** **Update** (<kbd>↩</kbd>) runs `actions.update`, and <kbd>⌘K</kbd> also offers **Remove**, with a confirmation. The offer row's **Install** asks too. Each returns `refresh` with a toast, so the list is read again; a failed one toasts its reason, such as that an extension can't update or remove itself. Every action is reached from the keyboard.
- **Capabilities:** `extensions: ["read", "install", "remove"]`. Reading runs while you type; installing, updating and removing need the action you chose, and one deadline bounds each whole call.

## Files

| Path              | What                                                                                               |
| ----------------- | -------------------------------------------------------------------------------------------------- |
| `package.json`    | The manifest.                                                                                      |
| `main.ts`         | The rows, the offer, and the three actions.                                                        |
| `fixtures/*.json` | Listing and narrowing, updating and removing, installing from a typed source, and self-protection. |

## Test it

```sh
dupin ext test examples/extensions/extension-manager
dupin ext render examples/extensions/extension-manager examples/extensions/extension-manager/fixtures/manage.json ext.png
```

Each fixture gives the packages in `replies.extensions`, in the extensions service's shape: `installed` is what `list` returns, and `available` is what a source installs or updates to. Installing, updating and removing change that state, so the step after one lists the result.
