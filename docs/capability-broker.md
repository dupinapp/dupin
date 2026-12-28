# Capability broker

`dupin-broker` is the authority model every extension host service goes through (#12, #96, #218). It decides whether an installed package may perform an operation, remembers the user's decisions, and invalidates work when authority is taken away. It performs no OS, network, file, or process operations itself and never prompts. `dupin-extension-bridge` connects it to guest JavaScript, the host services, and Settings; see [The broker bridge](#the-broker-bridge).

It replaces `dupin-plugin-policy`, which had the right invalidation semantics but the wrong shape: an in-memory registry of two unscoped capabilities keyed by opaque handles, with nothing persisted and no notion of a package revision. Its rules carry over: a new installation starts off and ungranted, enablement and grants are separate, OS access never grants extension authority, denied and restricted OS states don't prompt again, granting again never revives old permits, removed declarations lose their grants, and uninstalling forgets grants and enablement. Explicit blocks on specific builds survive removal.

## Declarations

A package declares the most it may do in `dupin.capabilities` of its `package.json`. `Capabilities::parse` validates it strictly: unknown capabilities and fields, wrong types, values out of range, and duplicates are errors, every problem is reported at once, and any problem rejects the declaration. Each diagnostic has the extension runtime's `code`, `field`, `message`, and optional `hint`.

```json
"capabilities": {
	"http": [{ "origin": "https://api.github.com", "methods": ["GET", "POST"] }],
	"files": { "notes": { "kind": "directory", "access": ["read", "list"] } },
	"exec": {
		"git-status": { "args": ["status", "--short", "{path}"], "output": true },
		"@script:open-in-zed": {}
	},
	"storage": { "quotaBytes": 1048576, "retentionDays": 30 },
	"clipboard": ["read", "write", "watch", "paste"],
	"dictionary": ["lookup"],
	"calendar": { "access": ["read"], "pastDays": 1, "futureDays": 30 },
	"contacts": ["read"],
	"windows": ["read", "arrange"],
	"context": ["frontmost", "document"]
}
```

| Capability   | Declares                                                                                                                                                                                                                                                                                 | One scope per     |
| ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------- |
| `http`       | Up to 32 canonical `https://host[:port]` origins (lowercase, no path, no `:443`) with their methods: GET, HEAD, POST, PUT, PATCH, or DELETE.                                                                                                                                             | origin            |
| `files`      | Up to 16 named scopes, each a `file` or `directory` with `read` and, for a directory, `list` access. Writes are rejected until they are designed.                                                                                                                                        | name              |
| `exec`       | Up to 16 named profiles, each an argument template whose `{input}` placeholders the exec service fills, or `@script:<name>` targets for the user's script commands. `output` asks to return output to the guest, up to `outputBytes` per stream.                                         | profile or script |
| `storage`    | A quota of 1 byte to 64 MiB and an optional retention of 1–3,650 days.                                                                                                                                                                                                                   | the capability    |
| `clipboard`  | `read`, `write`, `watch`, `fulltext` (watched text beyond 64 KiB) and `paste` (paste row actions).                                                                                                                                                                                       | access            |
| `dictionary` | `lookup`.                                                                                                                                                                                                                                                                                | the capability    |
| `calculator` | `evaluate`: arithmetic, units, and, while currency conversion is on, currencies at the rates Dupin keeps.                                                                                                                                                                                | the capability    |
| `snippets`   | `write`: adding, changing, and deleting the snippets the user stores in Dupin, which needs an activation. Reading them is not a scope; only the package Dupin ships for Snippets receives them.                                                                                          | the capability    |
| `calendar`   | `read` within `pastDays` and `futureDays` of today, each 0–366.                                                                                                                                                                                                                          | the capability    |
| `contacts`   | `read`, the names, organisations, email addresses, and phone numbers of the user's contacts. Its links open only from the `search` or view whose read returned them.                                                                                                                     | access            |
| `windows`    | `read`, the displays and the focused window, and `arrange`, moving and resizing it, which needs an activation.                                                                                                                                                                           | access            |
| `context`    | `frontmost`, the app in front when the panel opened, and `document`, the file its focused window showed. Neither requires an activation or separate macOS permission.                                                                                                                    | access            |
| `apps`       | `read`, the apps that run now with a place in the Dock, and `control`, hiding, quitting, and force quitting one of them, which needs an activation. Neither needs macOS access.                                                                                                          | access            |
| `audio`      | `read`, the sound outputs and inputs, which is the default, and an output's volume and mute, and `control`, choosing the default and setting an output's volume or mute, which needs an activation. Neither needs macOS access.                                                          | access            |
| `bluetooth`  | `read`, the Mac's paired Bluetooth Classic devices and whether each is connected (a Bluetooth Low Energy-only device may be missing), and `connect`, connecting or disconnecting one of them, which needs an activation. Both need macOS Bluetooth access.                               | access            |
| `reminders`  | `read`, the reminders not yet completed and those completed within `completedDays` (0–366, 0 when left out), and `complete`, marking one completed, which needs an activation. Both need macOS Reminders access. Its links open only from the `search` or view whose read returned them. | access            |
| `rows`       | For each kind of row Dupin's own sources find (`text`, `url`, `file`, `app`), the fields the package's filters and kind actions may receive: `title`, and `text`, `url`, `name`, or `path`.                                                                                              | kind              |
| `query`      | `read`: what is typed beyond the package's keyword, in the searches its matchers are composed into, and in the main search for the built-in it answers there (Calculator).                                                                                                               | the capability    |

A scope is written as `http:https://api.github.com`, `files:notes`, `exec:git-status`, `script:open-in-zed`, `storage`, `clipboard:read`, `dictionary`, `calculator`, `snippets`, `calendar`, `contacts:read`, `windows:arrange`, `context:document`, `apps:control`, `audio:control`, `bluetooth:connect`, `reminders:complete`, `rows:file`, or `query` in grant files.

## Checking an operation

A host service describes the operation as a `Request` and calls `Broker::check(package, revision, request, trigger)`. The trigger is set by the host from input it received: `Query` while the user types, `Background` for work nobody asked for just now, and `Activation` for a deliberate action. The answer is one of:

- **Allow**, with a `Permit` carrying the declared scope, its bounds, and, for files and exec, the path the scope is bound to: the one the user picked, or the one the manifest names (`path` or `program`), which the bridge resolves and binds when the user allows the scope.
- **Deny**, with a reason that renders as a user-facing sentence: not installed, a stale revision, unreadable grants, turned off, an invalid request (such as a path with `..`), an undeclared scope, beyond the declared scope (method, files access, script output, calendar window), a missing activation, revoked by the user, denied by the declarative base, or denied or restricted by the OS.
- **NeedsConsent**, carrying the revision and declared scope to show and whether it was never granted, needs fresh approval for a new revision, or needs OS access. `may_prompt` is true only for an activation, so the host never asks while the user types or in the background.

When the user grants it, the host passes that revision and scope back to `Broker::consent`. The broker refuses the approval if the package has since moved to another revision or declares the scope differently, so a consent never approves more than the user saw. Settings takes both from `Broker::revision` and `Broker::consents` when it renders the list.

HTTP methods other than GET and HEAD, exec profiles, script targets, clipboard reads, clipboard writes, and pastes need an activation. Reads, storage of the package's own data, clipboard watching, and an exec profile declared `background` don't: `background` is part of the scope the user approves, and consent says the program runs even while they type, so a revision that adds it asks again.

An effect the host performs itself on a package's behalf goes through the same check: a paste from a row or an action is decided as `Request::Clipboard(Paste)` with the activation that chose it, through `Bridge::permit_paste`. It returns a `PastePermit`, the only permit the paste path accepts for a package, and `Bridge::may_still_paste` checks it again just before posting ⌘V. Pasting needs macOS Accessibility, so Settings → Permissions lists packages that declare it on that row. The package that ports a built-in feature that pastes, as `snippets` does, pastes as that feature did: Dupin asks macOS for its own Accessibility access on the first paste and explains a refusal with the feature's notice before the broker decides the scope.

A service acts only within its permit: the HTTP service connects to the permit's origin, and the files service opens paths beneath the permit's binding, so its parsing can't disagree with the broker's. Redirects, resolved addresses, and symlinks are still the service's to check.

Before a session releases a result or performs an effect, it calls `Broker::validate_for(permit, session_generation)`. The installed package, permit and session must all have the same generation. Clipboard watches have no session and call `Broker::validate(permit)` to check the permit against the installation.

A service that looks its target up before an effect—such as moving the focused window, hiding or quitting an app, or changing a sound device—takes the check as an `Authority` and validates it once the target is found, immediately before the OS call that changes anything, so a scope revoked during lookup can't let the change through. A change made by several OS calls checks before each, so one revoked between them, as between a window's resize and its move, leaves the first in place. A permit holds only while the package keeps the same revision and generation, is enabled, and still holds the scope with the same binding and OS access.

## Generations

Every installed package has a generation that also stamps its cached results and actions. Revocation, disabling, a changed revision, declaration or binding, and a changed declarative base all advance the generation. Uninstalling invalidates it. For a macOS permission the package declares, the broker advances the generation when access leaves Allowed or moves from Not Determined to Denied or Restricted. A change from Denied to Restricted does not advance it again.

The bridge drops in-flight completions and cached results stamped with an older generation. A [shortcut](features/hotkeys.md#notes) waiting for consent also drops its row if the generation changes, including when you deny a request in Settings. A results cache may mix scopes, so the broker uses one generation per package. Generations never repeat in a process. Granting or enabling cannot revive old work, and revocation cannot undo completed effects.

## Grants

A [local build block](./features/extension-distribution.md#blocking-a-build-on-this-mac) takes precedence over every source of enablement, including a pinned base grant. It uses the package ID and content portion of the revision, so a new approval context cannot remove it. Removing grants preserves the blocked digests in the same encrypted record. Blocking advances the generation. Unblocking leaves the extension off until the user turns it on again.

The broker owns grants, keyed by package ID, scope and the approved revision. A revision combines the manifest and module digest with a separate digest of the sandbox profile, approval policy version and [source identity](./features/extension-distribution.md#the-installed-extensions-list). Use `dupin ext revision <folder>` for the current pin. For a managed install, point it at the installed folder so that Dupin can verify its source. Regenerate existing pins after upgrading. Home Manager does so when it rebuilds the declaration.

| Layer   | Where                                                                        | Role                                                                                               |
| ------- | ---------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Base    | A read-only file, such as Home Manager writes                                | Declared grants, denials, bindings, and enablement. Grants apply only to the `revision` they name. |
| Local   | The `extension-grants` namespace of [encrypted storage](features/storage.md) | The user's consents, with the scope as approved, and revocations and enablement.                   |
| Bundled | Registered by the app                                                        | First-party packages that ship in Dupin.                                                           |

The broker checks a scope for a local revocation, a base denial, a covering local grant for this revision, a base grant for this revision and a bundled pre-grant, in that order. If none applies, the scope is `Changed` when an older grant needs review and `Undecided` otherwise. A local choice can take access away. It cannot override a base denial.

In the base, `enabled = false` locks the package off across revisions. A pinned `enabled = true` applies only to that revision. Without a pin it applies only to the exact bundled copy. `Broker::is_enabled` reports an active package. `Broker::is_turned_off` covers explicit disables, blocked builds, unreadable grants and bundled packages that still default to off. Both return false for a new third-party package awaiting activation.

- **Approval context.** A change of source or policy clears positive local grants and asks the user to turn the package on again. This also applies to older approvals whose context is unknown. An explicit off switch and revocations survive. The scanner rechecks the context before reusing a compiled package or its catalogue. Include changes to the host's authority beyond the sandbox profile by advancing the approval policy version in `approval_context`.
- **Revisions.** `Broker::install` loads or updates a package's declaration and never grants. Local approvals for scopes that `Capabilities::requires_review` identifies are bound to the approved revision. These include commands, scripts, HTTP and the [data sources available alongside HTTP](features/extension-permissions.md#asking-for-more). Even a guest with no explicit read scope receives its own input. Settings groups methods by whether they need an action and names the matching origin for each group. The declaration determines this even before either scope has been granted. Other approvals carry over within the new limits unless the scope widens. Grants of scopes it no longer declares are forgotten, but revocations are kept, so a later revision that declares the scope again stays revoked rather than getting a base or bundled pre-grant back.
- **Bundled packages.** Only the shipped revision qualifies for bundled defaults. Running Apps and Contacts ship off. The other bundled packages start on. Bundled scopes are pre-granted except files and exec scopes, which are bound to a path when the user allows them, even when the manifest names the path. OS access is still requested on enable or first use. A modified copy has another revision, so it is third-party: off, with nothing granted. Because `install` carries approvals across revisions of a single package ID, the app assigns bundled packages separate IDs (`bundled:<name>`), so a folder package reusing a bundled name never inherits a grant or binding made for it.
- **Reloading the base.** A base read while running takes away at once what it no longer grants, but grants nothing new until the next launch: a configuration reload must never grant. The one exception is a fixed file replacing an unusable one (below), which restores the bundled pre-grants the unusable file withheld.
- **Unreadable grants.** Until the local grants are read, and whenever they can't be (a locked Keychain, data sealed with another key, a record this build can't read), the broker holds `Local::unreadable()`: nothing is granted, bundled pre-grants are suspended, and saving is refused rather than overwriting what is stored.

The crate manages no files directly: the host hands it a `LocalStore`, which keeps one record per package with any decision. `Local::load` reads and checks every record; `Broker::save` writes the record of each package whose decisions changed since a given point, and deletes the record of one left with none. `Broker::change_saved` makes a change and saves it, and undoes the change if either fails, so the broker never enforces a decision the store doesn't hold. The app's store is the `extension-grants` namespace, which the running launcher owns; `dupin ext remove`, a fresh `dupin ext install`, or `dupin ext eject` asks the launcher to forget a package's grants (`Bridge::forget_grants`) while it runs, and forgets them in the namespace itself otherwise.

```json
{
	"package": "bookmarks",
	"enabled": true,
	"scopes": {
		"http:https://api.github.com": {
			"decision": "granted",
			"revision": "sha256:…",
			"approved": { "type": "http", "origin": "https://api.github.com", "methods": ["GET"] }
		},
		"clipboard:read": { "decision": "revoked" }
	}
}
```

The base names packages the same way:

```toml
version = 1

[packages.bookmarks]
revision = "sha256:…"
enabled = true
grant = ["http:https://api.github.com", "files:notes"]
deny = ["clipboard:read"]
bindings = { "files:notes" = "/Users/me/Notes" }
```

An entry without a `revision` can disable a package or deny its scopes. It can enable only the exact bundled copy. Home Manager uses such entries for bundled packages under `bundled:<name>`.

`Base::parse` rejects the whole file only for a version it doesn't support or TOML it can't parse. A package entry it can't read, such as one with an unknown scope or a grant without a binding, is set aside alone, and `Base::problems` says why for Settings. Whatever that entry meant to deny is unknown, so the package fails closed: it is off, can't be turned on, and every scope it declares is denied by the base. As with any denial, a rejection in the base read at startup lasts until the next launch, even once the file is fixed.

A base file that exists but can't be used at all—because it can't be read, isn't TOML of the expected shape, or has an unsupported version—is `Base::unusable`; a missing file is an empty base. The unusable file carries the user's denials, none of which are known, so while it stands no package gets anything from the base or from a bundled pre-grant: only grants the user gave in Dupin, which Dupin recorded itself, apply. Packages still load, stay on as they would be, and answer whatever needs no capability, and `Base::problems` names the file and the parse error for Settings. Reading a fixed file again restores the bundled pre-grants at once, an exception to a reload never granting: they restore only what the build ships with. The fixed file's own grants and enables still wait for the next launch.

## OS permissions

Calendar reads need macOS Calendars access, reminders reads and completions need Reminders access, contacts reads need Contacts access, clipboard reads and watching need the pasteboard policy (Paste from Other Apps), pasting and both `windows` scopes need Accessibility, and both `bluetooth` scopes need Bluetooth. The host reads each status without prompting and reports it with `Broker::set_os_access`; macOS's write-only calendar or reminders access counts as denied. `Broker::os_consumers` lists every installed package scope that needs a permission so Settings → Permissions can show it beside the built-in features in `features::permission_uses`. `dupin_mac::privacy::Permission::of` maps each scope to its row: Calendars consumers join the Calendars row, Reminders consumers join the Reminders row (used only by extensions), Contacts consumers join the Contacts row, pasteboard consumers join the Paste from Other Apps row (also used by clipboard history), Accessibility consumers join the Accessibility row, and Bluetooth consumers join the Bluetooth row (used only by extensions). `dupin_mac::privacy::Prompts` coordinates the macOS prompts for Calendars, Reminders, and Contacts across the launcher and Settings, keeping at most one in flight per permission. Whenever macOS's answer for a permission changes, `Bridge::set_os_access` marks every package that needs it as changed and, once macOS has answered (allowed or refused), drops any requests waiting on it so a catalogue read under the old answer (such as an empty contacts list) is read again. Once macOS refuses a request from the package's own code for a granted scope's permission (`Bridge::os_refused`, cleared when macOS's answer changes), the keyword shows where to change it—with **Open System Settings** unless it can't be allowed on this Mac or build—instead of a request nothing can answer. Holding such a scope alone shows nothing: Dupin's own effects (such as a paste that falls back to copying) and watches explain or work around a refusal themselves. `Access::os_access` and `PermissionStatus::os_access` convert what macOS reports into the `OsAccess` value passed to `set_os_access`.

## OS-backed services

`dupin-host-services` provides a service for each OS-backed capability: `dictionary`, `calendar`, `reminders`, `contacts`, `clipboard`, `windows`, `context`, `apps`, `audio`, and `bluetooth`. Each service defines a narrow backend trait and a `Fixture` for tests, validates and bounds its inputs and results, and returns serialisable data or a `ServiceError` whose `code` a guest can branch on. `dupin-mac` implements the macOS backends: `SystemDictionary` (backing the bundled Dictionary extension); `EventStore` (backing the bundled Calendar search extension); `ReminderStore` (reading and completing reminders through EventKit on a dedicated per-thread store created only once Reminders access is allowed); `ContactStore` (reading unified cards through Contacts.framework for the bundled Contacts extension); `GeneralPasteboard`; `window_management::Windows` (reading and moving the focused window of the app the panel opened over through the Accessibility API); `running_apps::RunningApps`; `audio::SoundDevices` (listing sound devices and setting the default, an output's mute, and its virtual main volume—the one the menu bar slider controls—through CoreAudio's property API); and `bluetooth::PairedDevices` (listing, connecting, and disconnecting paired devices through IOBluetooth on a dedicated thread running a run loop, waiting a bounded time for a connection to open or close).

The services read OS access themselves and never prompt: a call while macOS hasn't been asked returns `needs-permission`, which the host can turn into a Request Access row. Each service enforces its own safety boundaries: the calendar service checks the range against the permit's `Bounds`; the reminders service completes only an EventKit reminder (never an event whose identifier it is handed) and abandons a read whose search has gone; the contacts service builds each address's `mailto:` and each number's `tel:` and `facetime:` link itself, omitting any address or number it can't make safe; the clipboard service refuses reads and writes without an activation trigger in addition to the broker's checks; the windows service refuses frames that aren't finite, are out of bounds, or lie off every display; the audio service reaches only devices listed for the requested direction by UID and returns `not-found` for any other; and the bluetooth service returns `null` for an address no paired device has, so a package can't pair with or reach nearby devices. Clipboard watches share one subscription to the monitor thread that clipboard history uses, read each copy once, and deliver on dedicated threads so a slow guest never blocks the monitor; before reading anything, reads and watches skip concealed, transient, and auto-generated copies, as well as copies from ignored apps or (while any app is ignored) copies the monitor didn't see land. A clipboard watch can attach a handle to a file it delivers when the package also has storage access. The bridge checks the watch and the storage grant without asking for consent. A later clipboard write needs its own permission and must present a matching path and handle from that package's storage namespace.

## Held links

Some links a service finds must not reach a guest, though a package may offer to open them: the link that joins a calendar event's call carries the meeting's passcode, and a package that read it could send it anywhere it may reach. The bridge holds such a link for the package and hands the guest a held link instead, `held://` and a number, which says nothing of what it opens. The calendar service holds each event's `meeting` this way and tells the guest only its provider; it also strips such links from the event's title, URL, and location before a query matches them, so a query can't probe for a passcode either.

A held link is offered like the calendar's own `link`: only as an `open` action on a row from the call whose reply handed it over, in `search` or a view, never in a catalogue, which outlives the call. Dupin turns that action into its own request rather than an Open URL, so no [kind action](features/advanced.md#kind-actions) or other code sees the held link either. When the user chooses it, `Bridge::open_held` resolves it to the link, and Dupin opens that, but only while the package is on and keeps the generation it had when the link was last handed over: a revocation, disabling, or new revision takes every link held for it away, and choosing one then shows a notice to search again. A package handed the same link again gets the same number until its generation moves on; after that it gets a new one, so an action kept from before still opens nothing. The bridge holds at most 1,024 links, forgetting the oldest first.

Holding a link widens nothing the scope allows: the package learns less than it would from the link itself, and only the user's choice opens it, so the consent text and the scope stay as they were.

## The broker bridge

`dupin-extension-bridge` is the only way a guest reaches a host service. The `dupin` module's functions queue each request in the guest; the extension host sends it to the app over the helper's socket (protocol version 3), and the app answers it with the `Session` it made for that one call. A session is stamped with the package, its installed revision and generation, and the trigger the app saw: `Query` for a search while the user types, `Activation` only for an item action the user chose, `Background` for a watched event. The guest never names any of them.

A [guest session](../crates/dupin-extension-bridge/src/lib.rs) records which links this call may open and whether it encountered a macOS refusal. Dupin can also act for a package, for example to draw an image or prepare a clipboard event. These paths use the same package identity and generation without creating a guest session. Drawing an image fails with `needs-consent` if storage needs approval. A watch omits the file handle in that case. Neither queues a prompt.

The [bridge](./development.md#host-effects) handles a guest request in four steps.

1. It selects the exact method and decodes its arguments. Unknown methods return `unknown-operation`, even with malformed arguments. Unknown fields, wrong types and oversized values are `invalid` before the broker sees the request.
2. It builds the broker `Request` and calls `Broker::check`. A call whose generation has moved on is `revoked`.
3. It runs the service within the permit. For example, a file read stays within the selected root and a storage write checks quota and retention against the stored data as part of the write.
4. It checks authority at the point of a change and rechecks protected reads before returning them. A service that receives an `Authority` checks it immediately before the OS call. `Broker::validate_for` rejects permits from an earlier generation. The bridge also checks whether the call has ended.

A reply can issue the `link` of an event, reminder or contact, a held meeting link, and a contact's email, phone and FaceTime links. The extension host rejects a row with `invalid-url` unless it opens a web URL, a Dictionary word or a link issued to this call. A catalogue outlives the call and cannot use its issued links.

`NeedsConsent` fails the request with `needs-consent` and keeps a `ConsentRequest` (the revision and declared scope to show) for the panel and Settings. Before activation, Dupin builds a keyword's Turn On row from the manifest without calling the guest. A disabled package cannot start a guest call. The broker also refuses a request reaching it while disabled. For scopes that require review, the panel opens Settings and offers no Allow action. Allow passes that revision and scope back to `Broker::consent` and turns the package on. It re-runs no action the guest asked for: the panel takes the answered row away and, after Allow or Turn On there, runs the current search again like any other query so the package's rows or its next question appear. While a keyword search shows a question, the failure the refusal caused is logged but not shown. Deny revokes the scope. A guest result is shown only while the generation it started at is current, so a revocation mid-call drops the rows it produced.

The bridge owns the grants: the base `extension-grants.toml` beside `config.jsonc` (written by Home Manager, keyed by each package's `package.json` name with the revision `dupin ext revision` prints) and the local grants in the `extension-grants` namespace, saved after every decision and never overwritten when they couldn't be read. Because a Home Manager switch rewrites the base, the bridge re-reads it with `Broker::replace_base` before each call, each request, each delivered clipboard change, and each save whenever its modification time, size, or inode changes. The launcher alone writes the local grants while it runs: it reads them once with `Bridge::open_grants` on a dedicated thread at launch (and again when the panel shows while they couldn't be read), and `Broker::replace_local` loads them. The installed extensions list keeps no grants; `dupin ext list` asks the running launcher for each package's granted scopes, or reads the namespace itself when the launcher isn't running, and `dupin ext remove`, like a fresh `dupin ext install` of a name, forgets the package's grants the same way. The [approval revision](#grants) covers the manifest, modules, source and sandbox policy.

The app reports OS access as each Settings → Permissions row reads it—at startup, when the panel shows, and when Settings regains focus—without prompting, and lists `os_consumers` by name on those rows. Clipboard watches subscribe only while the package is on, holds `clipboard:watch`, and macOS allows the pasteboard, and coalesce a burst of copies to the newest. Tests run guest JavaScript through the sandboxed helper against in-memory services and never touch the network, the clipboard, calendars, contacts, or OS permissions.

Bundled packages go through the same bridge. The app calls `Bridge::set_bundled` before installing the active revision of each package. The [bundled defaults](#grants) apply only to a matching copy. The app handles first use itself until activation. Explicitly disabled and blocked builds cannot run. The bridge makes each decision with `Broker::change_saved`, so a switch, grant, or revocation that can't be saved changes nothing.
