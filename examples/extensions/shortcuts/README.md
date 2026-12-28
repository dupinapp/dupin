# Shortcuts

Searches the shortcuts from the macOS Shortcuts app and runs the one you choose.

| Keyword   | `sc`                                                                                |
| --------- | ----------------------------------------------------------------------------------- |
| Command   | `shortcuts`                                                                         |
| Installed | No: an example; install it with `dupin ext install ./examples/extensions/shortcuts` |
| API docs  | [Exec](../../../docs/features/extension-permissions.md#exec)                        |

## Using it

Type `sc` and <kbd>Space</kbd> to list your shortcuts by name.

| Key           | Does                                                 |
| ------------- | ---------------------------------------------------- |
| <kbd>↩</kbd>  | **Run**, after you confirm. Nothing runs on its own. |
| <kbd>⌘K</kbd> | Also offers **Copy Name**.                           |

A shortcut can do anything you built it to do. It runs outside Dupin's permissions and can change files, send data or control apps. Run only shortcuts you trust, and read the confirmation each time. Running one needs your choice every time: Dupin asks first, with **Cancel** selected, and nothing runs on its own.

Names come from macOS and are cleaned before display: control and invisible characters become spaces, and long names are cut to 120 characters and 477 bytes so the longest message fits in 512 bytes. A name that starts with `-` is shown as text and is never passed to a program. When two shortcuts have the same name, ignoring case, their rows show the first eight characters of the identifier in the subtitle, and the question shows the same start. Identifiers are compared without regard to case. The row shows the cleaned name. **Run** sends only the identifier from the same list line, checked as a UUID and found again in the current list; no name reaches the program. **Copy Name** copies the name shown in the row.

Dupin's own shortcuts are global key bindings. This package adds a search for macOS shortcuts, which Dupin has no built-in search for.

## Permissions

| Profile | Runs                                         | Why                                  |
| ------- | -------------------------------------------- | ------------------------------------ |
| `list`  | `/usr/bin/shortcuts list --show-identifiers` | The list. It may run while you type. |
| `run`   | `/usr/bin/shortcuts run {id}`                | Only from **Run**.                   |

Both programs run directly, without a shell, with the paths written in [`package.json`](./package.json). The `run` profile takes one placeholder, `{id}`, which the extension fills only with a checked UUID from the list. A shortcut can do anything you built it to do, outside Dupin's permissions, so allow the `run` profile only for code you trust.

## Privacy

The extension receives the name and identifier of every shortcut. Names can reveal what you automate. It declares no storage or network access, but a shortcut you run may send data anywhere it was built to.

## Limits

- The list holds 500 rows. If you have more shortcuts, it shows the first 499 by name, and a last row says how many were left out.
- The `list` profile gets about 1.75 seconds while you type, the 2-second query deadline less a 0.25-second margin. A slower `shortcuts list` fails with a timeout message, which is different from the message for another failure.
- The `list` profile keeps up to 256 KiB of output. A larger list is refused.
- No input is passed to a shortcut and its output is not read.
- A run is limited by the time Dupin gives an action, a little under 30 seconds; Dupin stops one that takes longer.

## Test it

```sh
dupin ext test examples/extensions/shortcuts
```

The fixtures hold made-up shortcuts, so nothing is listed or run on your Mac.
