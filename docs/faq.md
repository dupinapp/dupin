# FAQ

Short answers, each with the page that has the details.

## Getting started

<details>
<summary>What is Dupin?</summary>

A lightweight, always-ready launcher for the Mac. Press the hotkey, type a few letters or a keyword, and press ↩. See [Using Dupin](./usage.md) and [Philosophy](./philosophy.md).

</details>

<details>
<summary>Which Macs and macOS versions does it run on?</summary>

Apple silicon Macs on macOS 14 or later. See the [download page](https://dupin.app/download/).

</details>

<details>
<summary>Is there a Windows or Linux version?</summary>

No, Dupin is for macOS only. A Linux port is deferred and Windows is out of scope ([Sync design](./design/sync.md)).

</details>

<details>
<summary>How do I install and update it?</summary>

Install the Homebrew cask or build it with Nix; both are listed on the [download page](https://dupin.app/download/). Release builds update themselves automatically, and running **Update Dupin** in the main search checks immediately ([Updates](./features/updates.md)). Nix builds are updated through Nix.

</details>

<details>
<summary>How do I uninstall it?</summary>

Remove the app the same way you installed it. Your configuration, encrypted data and Keychain key stay until you delete them, and deleting them erases your data permanently ([Uninstalling](./uninstall.md)).

</details>

<details>
<summary>Why doesn't <kbd>⌘</kbd><kbd>Space</kbd> open Dupin?</summary>

macOS delivers a keyboard shortcut to only one app at a time, so Spotlight's shortcut (or another launcher's) must be disabled or reassigned first. [Freeing the hotkey](./features/hotkeys.md#freeing-the-hotkey) walks through the steps, and Dupin reports a conflicting hotkey in the panel and in its log.

</details>

<details>
<summary>How do I see every keyword?</summary>

Type <kbd>?</kbd> in the panel. [Keywords](./features/keywords.md) lists them.

</details>

<details>
<summary>Can I add my own shortcuts and aliases?</summary>

Yes. `aliases` in `config.jsonc` lets you define your own shorthands for a command, an app, a web search or a file, and global shortcuts open a command from any app ([Aliases](./features/keywords.md#aliases), [Shortcuts](./features/keywords.md#shortcuts)).

</details>

## Privacy and data

<details>
<summary>Does Dupin send any data?</summary>

Official releases send one anonymous ping a day containing a random ID, the Dupin version, the release channel, the macOS major version and the CPU architecture, and never anything you search or open. You can turn it off in Settings or by setting `"telemetry": false`; Nix and source builds never send telemetry ([Telemetry](./features/telemetry.md)).

</details>

<details>
<summary>Where is my data kept, and is it encrypted?</summary>

Locally on your Mac, encrypted on disk with a key stored in your Keychain, with no account required ([Encrypted storage](./features/storage.md)).

</details>

<details>
<summary>Can I sync between Macs?</summary>

Yes, end-to-end encrypted, through a folder another tool already syncs, such as iCloud Drive, with no Dupin server. Today, sync covers usage history ([Sync](./features/sync.md)).

</details>

<details>
<summary>Which macOS permissions does it ask for, and when?</summary>

Accessibility, Bluetooth, Calendars, Contacts and Paste from Other Apps, only when you enable or use a feature that needs them. Launching Dupin, opening Settings and reloading never trigger permission prompts ([Permissions](./features/permissions.md)).

</details>

## Extensions

<details>
<summary>How do I write an extension?</summary>

An extension is a TypeScript or JavaScript package. `dupin ext new` creates one, and `dupin ext test` and `dupin ext render` check it ([Developing and testing extensions](./features/extension-testing.md), [Extensions](./features/extensions.md)).

</details>

<details>
<summary>Can an AI agent write one?</summary>

Yes, an extension is plain text that an agent can write and verify. Running `dupin mcp --workspace DIR` gives an agent tools to check, run, test and snapshot packages in `DIR` ([MCP server](./features/mcp.md#extension-tools), [Testing through MCP](./features/extension-testing.md#through-mcp)).

</details>

<details>
<summary>Are extensions safe?</summary>

Each extension runs in a sandboxed helper process that cannot open files, access the network or launch programs on its own. It can only use the capabilities it declares and you approve, and you can revoke those grants at any time, though you should still only install extensions you trust ([Extension capabilities](./features/extension-permissions.md#security-model)).

</details>

<details>
<summary>Is there an extension store? How do I find extensions?</summary>

There is no store. Extensions are installed from Git, and `dupin ext search` lists public GitHub repositories tagged with the [`dupin-extension` topic](https://github.com/topics/dupin-extension), marked as unreviewed ([Finding packages](./features/extension-distribution.md#finding-packages)).

</details>

<details>
<summary>Can I use npm packages in an extension?</summary>

Yes. Create the package with `dupin ext new <dir> --bundle`, add dependencies with `bun add`, and run `dupin ext build .` to bundle them into a single module with Rolldown. The scaffold's workflow automatically rebuilds and commits that bundle whenever a push to `main` changes its sources. Node built-ins such as `fs` are not available, so any dependency that imports one will fail the build. See [`examples/extensions/change-case`](../examples/extensions/change-case) for a working example ([Building a bundle](./features/extension-distribution.md#building-a-bundle)).

</details>

## Comparisons

<details>
<summary>How is Dupin different from Alfred?</summary>

Dupin carries forward Alfred's keyword-first workflow: a short keyword followed by Space reaches anything. Dupin's extensions are plain text, so AI agents can write them just as easily as you can ([Philosophy](./philosophy.md)).

</details>

<details>
<summary>How is Dupin different from Raycast?</summary>

Dupin stays focused on being a launcher, the doorway to your desktop, and grows through small extensions rather than becoming a place where programs run. Its extensions are plain TypeScript whose UI Dupin draws itself, installed directly from Git ([Philosophy](./philosophy.md)).

</details>

<details>
<summary>Will AI or a better Spotlight make launchers unnecessary?</summary>

Spotlight keeps getting better and works well for many people. Dupin is for people who want keyword-first, predictable, extensible control: when you know what you want, a few keystrokes beat describing it to a model. AI changes how tools are built rather than whether you need them, since an agent can write an extension once and you can then run it without a model ([Philosophy](./philosophy.md)).

</details>

## Project

<details>
<summary>Is Dupin open source?</summary>

Yes, under [GPL-3.0-or-later](https://github.com/dupinapp/dupin/blob/main/LICENSE). Contributions are made under the [CLA](https://github.com/dupinapp/dupin/blob/main/CLA.md) ([Contributing](https://github.com/dupinapp/dupin/blob/main/CONTRIBUTING.md)).

</details>

<details>
<summary>How fast is it?</summary>

App search shows results in under 3 ms after each keystroke at the 95th percentile, measured in CI on every change to the app ([Philosophy](./philosophy.md#fast-by-rule), [Keypress latency](./development.md#keypress-latency)).

</details>

<details>
<summary>Why is it called Dupin?</summary>

After C. Auguste Dupin, Poe's detective and the origin of the lineage behind Sherlock, Watson and Alfred ([The name](./name.md)).

</details>

<details>
<summary>Where do I report bugs or ask questions?</summary>

On [GitHub issues](https://github.com/dupinapp/dupin/issues).

</details>
