# Permissions

Settings → Permissions shows which features use each macOS permission, displays the current status and lets you request or manage access.

## Open it

Open **Settings → Permissions** (<kbd>⌘,</kbd> in the panel). An extension's own grants are managed in **Settings → Extensions**.

## What you see

- One row each for Accessibility, Bluetooth, Calendars, Reminders, Contacts and Paste from Other Apps. Bluetooth, Reminders and Contacts are used only by extensions.
- Under each row, the features and installed extensions that use that permission, with extensions you haven't allowed marked.
- The permission's status, such as **Allowed**, **Not asked yet**, **Denied**, **Restricted** or **Add only**.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/permissions-dark.png" />
<img alt="Settings → Permissions: Accessibility, Bluetooth, Calendars, Reminders, Contacts and Paste from Other Apps, each with its status and a Request Access button." src="../images/settings/permissions-light.png" width="760" />
</picture>

## What you can do

| Key / action                                                                                     | What it does                                                                               |
| ------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ |
| **Request Access**                                                                               | Requests a permission from macOS for the first time, even while the related feature is off |
| **Open System Settings**                                                                         | Manages an existing decision in System Settings                                            |
| Turn on **Calendar search**                                                                      | Asks for Calendars access when needed                                                      |
| Turn on **Contacts** in Settings → Extensions                                                    | Asks for Contacts access when needed                                                       |
| Turn on **Paste snippets**                                                                       | Asks for Accessibility when needed                                                         |
| Record a **Selection hotkey** for the first time                                                 | Asks for Accessibility when needed                                                         |
| **Allow**, **Deny** above an extension's results; **Allow**, **Revoke** in Settings → Extensions | Decides what an [extension](#extensions) may use                                           |

## Notes

- Starting Dupin, opening Settings and reloading configuration only check access; they never prompt for permissions.
- A feature enabled through `config.jsonc` can prompt on first use.
- File search uses the Spotlight index and needs no grant.
- Granting macOS access to Dupin never grants it to extensions; each extension also needs your own grant.

<details>
<summary>When the status refreshes</summary>

Dupin refreshes the status when a Calendars, Reminders or Contacts request finishes and whenever Settings regains focus. While a request is open, the row shows **Waiting for macOS**; it can also show **Request incomplete**, **Not allowed**, **Unknown** or **Unavailable**.

</details>

## Extensions

macOS grants access to Dupin as a whole, but that never lets an extension use it. Each extension also needs your own grant for each thing it declares, such as a specific website, a folder you pick or reading the clipboard. Dupin keeps these grants itself, separately from macOS, in its [encrypted storage](./storage.md#built-in-namespaces).

- An extension you add starts off, with nothing granted.
- When it asks for access, the panel offers **Allow** or **Open Settings**. You can also choose **Deny** in <kbd>⌘K</kbd>.
- Turning an extension off or revoking a grant takes effect immediately.
- Review commands, scripts and combined local data and HTTP access in Settings. Each new revision needs fresh approval for these.

<details>
<summary>How extension grants work</summary>

- An extension you add starts off, with nothing granted. When it first asks for something, the panel offers to turn it on; turning it on grants nothing.
- Settings → Extensions shows pending requests and the state of each permission. Check the full command and when it can run, or what data could go to which site. Choose a path there if needed. Allowing in the panel repeats the search. A [shortcut](./hotkeys.md#notes) can resume its row if you grant access within two minutes. **Deny** cancels it.
- Dupin never shows a prompt of its own: not at startup, when opening Settings, on reload or for background work. A request row appears only beside the results of the extension that asked, and nothing changes unless you choose **Allow**, **Deny** or **Request Access**.
- Only an action you choose lets an extension send HTTP requests other than GET or HEAD, run a program or script, or read or write the clipboard. The one exception is a program you allowed to run in the background, whose request says so. Dupin attaches that to the call itself; the extension cannot claim it.
- Turning an extension off or revoking a grant takes effect immediately: an extension turned off stops answering its keyword, its in-flight results are dropped, its clipboard watch stops and allowing it again does not bring them back.
- An update needs approval for any wider scope. Dupin drops unused grants and keeps revocations. See [Asking for more](./extension-permissions.md#asking-for-more).
- Grants are stored in Dupin's [encrypted storage](./storage.md#built-in-namespaces), never in plaintext. Home Manager can declare grants and denials ahead of time in `extension-grants.toml` beside `config.jsonc`; a choice made in Dupin can take a declared grant away, but never widen it. See [Extensions](./extensions.md#declaring-them-with-nix) for the format.
- [Extensions that ship with Dupin](./extensions.md#bundled-extensions) are on by default with their own grants in place, though they still need macOS access. Running Apps and Contacts are the exceptions: each stays off until you turn it on in Settings → Extensions, and then holds its grants as the others do. A copy you change, such as one made with `dupin ext eject`, is treated like any other extension and loses those grants.

</details>

<details>
<summary>Extensions and macOS access</summary>

An extension that reads calendar events needs Calendars access; one that reads contacts needs Contacts access; one that reads or watches the clipboard needs Dupin to be allowed to paste from other apps; one that pastes or reads and moves windows needs Accessibility; and one that lists or connects your paired Bluetooth devices needs Bluetooth. Until macOS allows access, the extension's request fails and asks for it with **Request Access**. An extension allowed to see the file you were viewing ([`context:document`](./extension-permissions.md#context)) uses Accessibility only once another feature has it, and never asks for it.

Aside from **Request Access**, the only thing that asks macOS is turning on a bundled extension that ships off, and only for what its grants need, since its switch is the feature's switch: turning on Contacts asks for Contacts access, while Running Apps needs none. Turning on any other extension, Calendar or Clipboard history among them, never asks macOS; their features' own settings do. Turning on the extensions folder itself never asks macOS for any of them.

Settings → Permissions lists extensions alongside built-in features under Accessibility, Bluetooth, Calendars, Contacts and Paste from Other Apps, naming each installed extension that declares them and marking any you haven't allowed. See [Capability broker](../capability-broker.md) for the rules.

</details>

## Paste from Other Apps

The **Paste from Other Apps** row covers clipboard history and extensions that read the clipboard. Clipboard history records in the background only while this permission is set to **Always Allow**. **Request Access** on this row reads the clipboard once so macOS asks; turning clipboard history on only checks the policy.

<details>
<summary>macOS versions and the pasteboard policy</summary>

On macOS versions that report the pasteboard access policy, clipboard history records in the background only while it is set to **Always Allow**; earlier versions have no policy, so the row shows **Allowed**. **Request Access** reads the clipboard once so macOS asks and lists Dupin in System Settings; turning clipboard history on only checks the policy. If macOS is set to ask or deny, **Open System Settings** goes to Privacy & Security, where you can always allow Dupin to paste from other apps.

</details>
