# Philosophy

**Back to basics.**

**A launcher should be the doorway to your desktop, not a replacement for it.**

In its author's view, Dupin is what Alfred was meant to be: a simple, extensible launcher built for search, with extensions agents can write.

It owes its shape to LaunchBar, Quicksilver, Alfred, Spotlight and Raycast, and to everyone who built them ([the name](./name.md) tells their story). Its composable model of sources, filters and kinds comes from Shougo Matsushita's [unite.vim](https://github.com/Shougo/unite.vim), [denite.nvim](https://github.com/Shougo/denite.nvim) and [ddu.vim](https://github.com/Shougo/ddu.vim) ([Shougoism](https://zenn.dev/shougo/articles/vimconf-2024)). Thank you.

<DesignChoices>

- **A doorway, not a replacement.** The launcher gets you to your desktop; the desktop is where work happens.
- **The panel is transient.** It appears, you act, it vanishes. Windows keep what you want to keep.
- **Same keys everywhere.** What you learn once works in every search and every extension.
- **Extensions agents can write.** What falls outside a launcher's job is an extension that you or an agent can write, not part of the core.

</DesignChoices>

## Back to basics

<span class="japanese-quote" lang="ja">温故知新</span>: revisit the old to understand the new. Press the hotkey, type a few letters and press <kbd>↩</kbd>; a short [keyword](./features/keywords.md) followed by <kbd>Space</kbd> reaches everything else, and <kbd>?</kbd> lists them all. That is the whole interface, and it stays that way.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/basics-dark.webp" />
<img alt="Typing cal and Space lists upcoming events; pressing ⌫ on an empty query backs out, and ? lists every keyword." src="images/philosophy/basics-light.webp" width="680" />
</picture>

<details>
<summary>Alfred's muscle memory and how Dupin learns from your choices</summary>

Dupin preserves Alfred's muscle memory by default: pressing <kbd>Space</kbd> on an empty query enters file search, and typing `in` followed by <kbd>Space</kbd> searches inside files ([Files](./features/files.md), [Using Dupin](./usage.md#keys)). You switch search modes right from the query, without learning or assigning extra shortcuts, and it's one of the things the author values most about Alfred. Typing a path that starts with `~/` or `/` opens [Folder browsing](./features/folder-browsing.md) at the deepest folder it names, just as Alfred does: a path you already know takes you straight there, even to folders Spotlight doesn't index.

It learns from what you choose, just as LaunchBar and Alfred do. Dupin remembers which result you opened for a given query, so the same query puts that result first among equally good matches, and a shorter prefix of a previous query boosts it as well. Past choices count less as they age, so old habits give way to new ones. Alongside that, it tracks frecency (how often you open an item, weighted towards recent use) using the same age buckets as Firefox's address bar. Both live in [`history.rs`](../crates/dupin-core/src/history.rs), and neither will ever rank a scattered match above a match at the start of a word. The same few letters take you to what you want every time, and you get faster the more you use it ([Apps](./features/apps.md) documents the ranking).

</details>

## A doorway, not a replacement

A launcher at its best disappears: you summon it, type a few letters, press <kbd>↩</kbd>, and it's gone. Nothing goes into the core that makes you spend time operating the launcher itself.

<div class="doc-pair">

<LauncherLoop>

Hotkey, a few letters, ↩, gone.

</LauncherLoop>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/doorway-dark.webp" />
<img alt="Typing ma puts Maps first, ready for ↩." src="images/philosophy/doorway-light.webp" width="680" />
</picture>

</div>

## The panel is transient

The panel starts the work, and a window keeps it. A [snapshot](./features/snapshots.md) saved with <kbd>⇧⌘S</kbd> waits in Dupin's window, on the Snapshots page beside its settings, ready to read later. A script's output streams to the [Script Output window](./features/scripts.md#output-and-cancellation).

There are two kinds of speed. One is how fast you start something, which is the launcher's job. The other is how efficiently you see a task through: stepping away, coming back, and juggling several things at once. That's what desktop windows are for. They hold your work in place, show multiple things side by side, let you pause and return, and keep contexts separate. A panel that appears and vanishes can't do that, so Dupin doesn't try: it gets you started, then hands off the rest. The panel is built for quick, one-shot tasks: look something up, act, done.

<div class="doc-pair">

<PanelHandoff>

The panel starts the work, and a window keeps it: a saved result waits on the Snapshots page of Dupin's window, and a script's output streams to the Script Output window.

</PanelHandoff>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/snapshots-page-dark.png" />
<img alt="Settings → Snapshots, with saved snapshots listed on the left and the selected dictionary entry on the right." src="images/philosophy/snapshots-page-light.png" width="680" />
</picture>

</div>

## Same keys everywhere

In every search and every extension, <kbd>↩</kbd> opens, <kbd>⌘↩</kbd> runs the alternate action, <kbd>→</kbd> or <kbd>⌘K</kbd> shows actions and <kbd>⌫</kbd> on an empty query backs out ([Keys](./usage.md#keys)).

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/same-keys-dark.webp" />
<img alt="⌘K shows actions for Maps; after pressing ⎋, the calculator evaluates 12*3, and ⌘K shows its actions too." src="images/philosophy/same-keys-light.webp" width="680" />
</picture>

<details>
<summary>Objects, actions and kinds</summary>

Dupin renders every extension's views itself, so an extension can't invent its own controls, and what you learn once works in every extension.

Quicksilver's object-and-action model lives on in Dupin's kinds: every row is text, a URL, a file or an app, and its kind determines its actions. For a file, <kbd>⌘K</kbd> opens [actions](./features/file-actions.md) such as Open with…, Move to… and Send to…; with [`[advanced]`](./features/advanced.md#kind-actions), you can add your own actions to every row of a kind, backed by a script, a URL or an extension. [`[aliases]`](./features/keywords.md#aliases) lets you define your own shorthand for a command, an app, a web search or a file.

</details>

## What Dupin won't build into the core

This is where Dupin draws the line on a launcher's job. Any of these can be built as an [extension](./features/extensions.md), which is what the extension platform is for.

- Note-taking.
- AI chat inside the panel.
- Team and collaboration features.
- Dashboards and other app-like views that hold state and need the panel to stay open.
- Fuzzy path matching across the entire disk, the way an editor's file picker works inside a single project. A typed path only opens [Folder browsing](./features/folder-browsing.md) at the folder it names.

## Fast, by rule

Dupin competes on the distance from intent to result rather than breadth of features, and CI measures both sides of it: how many keystrokes it takes for what you want to rank first ([Search quality](./development.md#search-quality)), and how long each keystroke takes to show results ([Keypress latency](./development.md#keypress-latency)).

<div class="doc-pair">

<LatencyFigure>

Under 3 ms from keystroke to the first frame showing results in the main search (95th percentile), measured by CI on every change to the app.

</LatencyFigure>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/philosophy/keystrokes-dark.webp" />
<img alt="Typing c, a and l one at a time; results narrow with each keystroke until Calendar ranks first." src="images/philosophy/keystrokes-light.webp" width="680" />
</picture>

</div>

<details>
<summary>How it's measured</summary>

Dupin runs in the background with no Dock icon, so the panel appears the moment you press the hotkey.

On every change to the app, CI measures how long a keystroke takes to reach the first frame showing its results. In recent runs, the main search stays under 3 ms at the 95th percentile, and every measured search is under 3.5 ms. A pull request's numbers are compared against `main`, and any regression is reported on the PR; because shared runner noise is larger than many real changes, that comparison doesn't block merging. What does block a merge is a bundled extension falling behind the native feature it replaced, or exceeding its budget when there is no native counterpart.

</details>

## Extensions agents can write

An [extension](./features/extensions.md) is a TypeScript or JavaScript package: plain text that you or an agent can write, test against fixtures and render from the command line. This clip shows `dupin ext render --record` replaying the Notes example's fixture ([Testing and rendering](./features/extensions.md#testing-and-rendering)).

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/extensions/notes-dark.webp" />
<img alt="The Notes example: typing note and Space lists New note; ⌘K and Return open its form, which is filled in with a title, a note, Pinned and a label, and ⌘Return saves it, leaving Groceries in the list." src="images/extensions/notes-light.webp" width="680" />
</picture>

<details>
<summary>Why text-first</summary>

In the author's experience, Alfred's workflows are hard to write by hand: you build them in the [Workflow Editor](https://www.alfredapp.com/help/workflows/) by placing objects on a canvas and connecting them. They are stored as plist files and can be generated programmatically, but that isn't how they're meant to be built, and the output is hard to read or review as text ([Workflow Configuration](https://www.alfredapp.com/help/workflows/workflow-configuration/)). That's why Dupin's extensions are text-first.

An extension's manifest lives in `package.json`, and `dupin ext test` and `dupin ext render` check it against fixtures. The calculator, calendar, clipboard history, dictionary and the other [bundled extensions](./features/extensions.md#bundled-extensions) are built the same way, and you can eject any of them to change it. Dupin bundles only what you expect a launcher to have out of the box; the rest, such as Processes, Repositories and Window Management, are [example extensions](./features/extensions.md#example-extensions) you can install from the repository.

</details>

<details>
<summary>Sandboxed, with no store</summary>

Dupin renders an extension's views; the extension runs in QuickJS-ng inside a sandboxed helper process and can't access anything on its own. Each extension declares the capabilities it needs, such as a specific website or a folder you choose; you approve each one individually and can revoke it at any time ([Asking for more](./features/extension-permissions.md#asking-for-more)).

There is no store. Packages are installed from Git and pinned by commit ([Installing and updating](./features/extensions.md#installing-and-updating)). To find what others have built, `dupin ext search` lists GitHub repositories with the [`dupin-extension` topic](https://github.com/topics/dupin-extension). They're marked as unreviewed because the capability broker protects you, not a review process ([Finding packages](./features/extension-distribution.md#finding-packages)).

</details>

## In the age of AI agents

AI moves from use time to build time. An agent builds the tool once; from then on, you invoke it with a single keyword, getting the same speed and the same result every time, without spending tokens or waiting on a model.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="images/running-apps/list-dark.png" />
<img alt="Typing quit and Space lists running apps: Safari (tagged Active), Notes, Music (tagged Hidden), Preview and Finder, each with its bundle ID." src="images/running-apps/list-light.png" width="680" />
</picture>

[Running Apps](./features/running-apps.md), rendered here from its test fixture, is one such tool: plain TypeScript that lists running apps and lets you hide or quit any of them, with no model behind it.

**A launcher for the age of AI isn't a launcher with AI built in; it's a launcher for people that AI can extend.**

<details>
<summary>Two paths: one for people, one for agents</summary>

An agent writes an extension in plain TypeScript and checks it with `dupin ext test` and `dupin ext render`, or through the MCP `ext_*` tools with `dupin mcp --workspace` ([Testing and rendering](./features/extension-testing.md#testing-and-rendering), [MCP](./features/mcp.md)). The result works offline unless the extension itself requires network access. That gives you the flexibility of AI when building tools, and the speed and predictability of a fixed tool when using them. Extensions run in a sandbox with only the permissions you grant, so code written by an agent is safe to run every day ([Extension permissions](./features/extension-permissions.md)).

When you know what you want, typing a few letters beats describing it to a model and waiting; agents shine when the goal is fuzzy or involves many steps. Dupin keeps the direct path as fast as possible for people and gives agents their own interfaces, `dupin … --json` ([CLI](./features/cli.md)) and MCP, instead of forcing both into one. The bridge goes both ways, and the final choice stays yours: picking from ranked candidates in an instant is the fastest way to decide, so with MCP's `pick` an agent presents its options in the panel, and you respond with a few letters and <kbd>↩</kbd>.

</details>

## Where your data lives

There is no account. Everything Dupin stores stays [encrypted](./features/storage.md) on your computer. If you turn on [sync](./features/sync.md), it moves between your computers through a folder you already keep in sync.

Dupin targets macOS on Apple silicon and Windows. Native features depend on what each operating system provides.
