# Apps

Dupin fuzzy-searches your installed apps and opens the one you pick.

## Open it

Show the panel and type part of an app's name.

## What you see

- One row per matching app, closest match first.
- When an app matches through one of its other names, that name is shown before its folder.
- Executable [script commands](./scripts.md) appear in the same list.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/apps/clip-dark.webp" />
<img alt="Typing mus lists Music first; ↓ moves to the next app and → shows its actions." src="../images/apps/clip-light.webp" width="680" />
</picture>

## What you can do

| Key / action                                 | What it does                                                                                                                                                                         |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| <kbd>↩</kbd>                                 | Open the app                                                                                                                                                                         |
| <kbd>⌘↩</kbd>                                | Reveal it in Finder                                                                                                                                                                  |
| <kbd>⌘Y</kbd>                                | Preview it with Quick Look                                                                                                                                                           |
| <kbd>→</kbd>, <kbd>⌘K</kbd> or <kbd>⌃K</kbd> | Show its actions: Open, Reveal in Finder, Quick Look, Pin to Recent Items or Unpin from Recent Items (with recent items on), Forget Usage on This Mac (with local history), Send to… |

Pinned apps appear at the top of the [recent items](./recent-items.md) list shown before you type. Recent items are off by default, and while they are off no app offers a pin, since there is nowhere to show it. Pins are saved in `pinned_apps` in `config.jsonc` and stay on this Mac. Typing a query keeps the normal match and usage ranking.

With [Running Apps](./running-apps.md) on, running apps also include **Hide**, **Quit** and **Force Quit…** in their actions.

Other keys: [Keys](../usage.md#keys).

## Search history controls

For an app with local history, press <kbd>⌘K</kbd> and choose **Forget Usage on This Mac**. This clears its local visits and learned queries. Other devices’ usage can still affect the order, and retiring another Mac moves its usage into this one, which can bring an app’s history back. Pins and [search recall](../usage.md#keys) are separate.

To exclude app results from learning, put their absolute paths, with no `~` or trailing slash, in `config.jsonc`, for example `"history_excluded_apps": ["/System/Applications/Notes.app"]`. Dupin ignores existing local and synced usage for those paths when ranking and listing recent items. Opening an excluded app skips query recall and usage recording. This setting follows the result path, regardless of which app was in front. It leaves earlier records intact. Use **Forget Usage on This Mac** to remove local ranking data.

### Pause search history

Type `pause history` in the main search and choose **Pause Search History**. Dupin clears the input and stops remembering until the panel closes, in every mode: it learns nothing from what you open, keeps no searches, recalls none with <kbd>↑</kbd> and saves no snapshots. Ranking, recent items and pins stay as they were, and what Dupin remembered earlier is kept.

Providers still receive the search text. This setting does not change extension permissions, network requests, clipboard history, script output or what other apps remember.

## Notes

- Dupin finds the `.app` bundles in `/Applications`, `/System/Applications` and `~/Applications`, one folder deep (so `Utilities` is included), as well as these apps macOS keeps elsewhere: Finder, Archive Utility, Directory Utility, Feedback Assistant, Keychain Access, Ticket Viewer and Wireless Diagnostics.
- An app matches by any name macOS knows it by:
  - the name Finder shows, localized (システム設定 for System Settings on a Japanese Mac);
  - its file name, when that differs;
  - Spotlight's alternate names and keywords: ChatGPT matches "Codex" (its former name), System Settings matches "System Preferences" and Safari matches "browser".
- Scripts with arguments open a separate argument field; their output can stay inline or stream into the Script Output window.

<details>
<summary>Ranking details</summary>

Matches rank in four tiers, best first:

1. The whole name, ignoring case, spaces and `.app` (`line` for LINE).
2. A name or word that starts with the query (`ar` for Ardia, `time` for FaceTime, `pass` for 1Password). A capital letter inside a name or a letter after a digit can start a word. Skipping a number counts against the match, so `pass` puts Passwords ahead of 1Password by default. Choosing 1Password for `pass` teaches Dupin that shortcut.
3. The name's initials, starting from its first word (`am` for Activity Monitor, `vsc` or `vscode` for Visual Studio Code, `ar` for Music by its other name Apple Radio).
4. Any other name containing the query's letters in order (`ar` in Calendar).

Within a tier, closer matches come first: initials that start every word rank above those that skip a word or stop short, and an app's own name ranks slightly above its other names. Usage moves up the apps you open most and those you opened for the same query, but only within a tier: however often you opened a looser match, it never hides a better one, such as an app whose name starts with what you typed. What you opened for a query counts in full for a few days, then less as it ages, with the same age steps as how often you open an app, so an app you once opened for `ar` by mistake gives way to the one you open for it now.

[System commands](./system-commands.md), scripts, System Settings panes and extension catalogues are ranked alongside apps in these same tiers and learn from your picks the same way: `lock` places Lock Screen, which it starts, above Clock, which only contains it. For equal matches, apps come first. An apps [matcher](./advanced.md#sources) other than `builtin.fuzzy` scores on a scale of its own, so apps are then listed before the others instead.

</details>

[Recent items](./recent-items.md) · [Keywords](./keywords.md)
