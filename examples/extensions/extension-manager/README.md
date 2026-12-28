# Extensions

Lists the extensions `dupin ext install` installs, updates one, removes one, restores those whose files changed, installs one from a typed GitHub source, and searches GitHub for more.

| Keyword   | `ext`                                                                                     |
| --------- | ----------------------------------------------------------------------------------------- |
| Command   | `ext`                                                                                     |
| Installed | No: an example; install it with `dupin ext install examples/extensions/extension-manager` |
| API docs  | [Extensions](../../../docs/features/extension-permissions.md#extensions)                  |

## How it's built

The smallest example of `extensions`.

- **`search(query)`** with `emptyQuery`: reads the installed extensions and lists them, at most 50, narrowed by name or keyword. A query that starts with `github:` or `https://` offers to install that source instead, unless it is already installed, in which case its row is listed. Each row shows the version, the keyword and, when so, that its folder is gone or its files changed since it was installed. Any other query adds a last row, **Search GitHub for** what you typed; typing never searches the network itself.
- **`views.found`**: the page **Search GitHub** pushes. It lists the repositories `extensions.search` found, kept in the page's state, marks the ones installed, and says why one can't be installed when its `package.json` isn't a package. Typing on the page narrows them by source.
- **Actions:** **Update** (<kbd>↩</kbd>) runs `actions.update`, and <kbd>⌘K</kbd> also offers **Remove**, with a confirmation. A row whose folder is gone or whose files changed puts **Restore** first: it asks, then runs `actions.sync`, which restores every such package from the commit it was installed from. The offer row's **Install** asks too, and so does a found repository's, which says nobody reviewed it. **Search GitHub** runs `actions.find`, which calls `extensions.search` from an action's 30 seconds rather than a query's 2, and toasts the reason when GitHub refuses, such as `rate-limited`. Each returns `refresh` with a toast, so the list is read again; a failed one toasts its reason, such as that an extension can't update or remove itself. Every action is reached from the keyboard.
- **Capabilities:** `extensions: ["read", "install", "remove"]`. Reading runs while you type; searching GitHub runs only from the action you chose; installing, updating, restoring and removing need the action you chose, and one deadline bounds each whole call.

## Files

| Path              | What                                                                                                                            |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `package.json`    | The manifest.                                                                                                                   |
| `main.ts`         | The rows, the offer, the found page, and the five actions.                                                                      |
| `fixtures/*.json` | Listing and narrowing, updating and removing, installing from a typed source, searching GitHub, restoring, and self-protection. |

## Test it

```sh
dupin ext test examples/extensions/extension-manager
dupin ext render examples/extensions/extension-manager examples/extensions/extension-manager/fixtures/manage.json ext.png
```

Each fixture gives the packages in `replies.extensions`, in the extensions service's shape: `installed` is what `list` returns, `available` is what a source installs or updates to, and `found` is the repositories a search may return, filtered by every word of the query. Installing, updating and removing change that state, so the step after one lists the result.
