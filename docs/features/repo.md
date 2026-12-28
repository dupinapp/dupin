# Repositories

An [example extension](./extensions.md#example-extensions) that lists the Git repositories on your Mac and opens one in your editor, terminal, Finder or its page on the web. It doesn't ship with Dupin; install it from [`examples/extensions/repo`](../../examples/extensions/repo).

## Install it

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/repo
```

Then turn on the extensions folder and **Repositories** in Settings → Extensions, grant access to the folders and programs it requests, and type `repo` <kbd>Space</kbd> followed by part of a repository's name, such as `ccusage` or `ryoppippi/ccusage`.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/repo/list-dark.png" />
<img alt="Repositories before anything is typed: dupin, ccusage, notes and scratch, dupin selected with its branch feat/repo two commits ahead, two changes, and its path, remote and last commit." src="../images/repo/list-light.png" width="680" />
</picture>

## What it does

- Lists every repository returned by `ghq list` as well as every folder containing `.git` under `~/ghq`, `~/src`, `~/Developer` and `~/Projects`, sorted by most recent commit. Repositories whose Git status has been read also show their branch, ahead/behind count relative to upstream and uncommitted changes.
- <kbd>↩</kbd> opens the repository in your editor and <kbd>⌘↩</kbd> opens it in your terminal. <kbd>→</kbd> or <kbd>⌘K</kbd> lists **Reveal in Finder**, **Open on GitHub**, **Copy Path** and **Copy Remote URL**.
- Typing never runs Git: Dupin filters the cached list returned by the extension, which refreshes every five minutes and reads Git status for a few repositories per cycle.
- Configure the editor, terminal, search folders and search depth in Settings → Extensions. Each folder and program is granted permission individually, and the extension continues working even if some are denied. See the [package's README](../../examples/extensions/repo/README.md) for all scopes and how the extension is built.

> [!TIP]
> Used to `ghq`? Add an [alias](./keywords.md#aliases) so `ghq` <kbd>Space</kbd> opens Repositories just like `repo`:
>
> ```jsonc
> {
> 	"aliases": { "ghq": "repo" },
> }
> ```
