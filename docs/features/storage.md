# Encrypted storage

Dupin keeps what it learns about you, such as clipboard history, snippets, snapshots, usage history and extension grants, encrypted on disk under a key in your Keychain.

## Open it

There is nothing to set up or open: Dupin creates and manages encrypted storage automatically. The files live in `~/Library/Application Support/Dupin/storage` (or `$XDG_DATA_HOME/dupin/storage` when set), and the key is a Keychain item that never leaves your Mac.

## What you see

- Nothing day to day: features read and write their data as usual.
- If a store cannot be opened, a notice on every Settings page explains why.
- Inside the storage folder, you will see only unreadable sealed files named with random IDs or hashes.

## What you can do

| Key / action                                  | What it does                                                            |
| --------------------------------------------- | ----------------------------------------------------------------------- |
| **Delete Data** in Settings → Extensions      | Discards that extension's stored data                                   |
| `dupin ext remove`                            | Removes the extension and discards its data                             |
| A fresh `dupin ext install` of the same name  | Discards any data left behind by an earlier install of that name        |
| **Revoke** `storage` in Settings → Extensions | Stops the extension from storing new data, while keeping what it stored |

## Notes

- A backup or copy of the data directory is unreadable without the Keychain item that holds the [data key](#the-data-key).
- If the key is missing or the data was sealed with a different key, Dupin leaves the stored data untouched, saves nothing until the store opens, and never falls back to plaintext. It never responds to a missing key by generating a new one that would orphan existing data.
- Encrypted storage protects against other user accounts, backups without the Keychain and a lost disk, but not against code running as your user; see [Threat model](#threat-model).

<details>
<summary>How owners use it</summary>

`dupin-storage` is the host store for data that must survive a restart without sitting on disk in plaintext. Each owner opens a dedicated namespace: native features open theirs by name, while extensions (such as the bundled clipboard history) access theirs through the broker's `storage` capability, which maps each installed package to an isolated namespace (see [Extension namespaces](#extension-namespaces)). Owners never see file paths or keys; they simply store and read back JSON records and the blobs they reference.

</details>

## What Dupin keeps where

Everything Dupin learns about you belongs in encrypted storage, organized into the namespaces defined in the [sync design](../design/sync.md#what-syncs). This table lists every file that holds such data and how it is stored.

| What                                    | Where                                                                        | Form                                                             | Syncs                                            |
| --------------------------------------- | ---------------------------------------------------------------------------- | ---------------------------------------------------------------- | ------------------------------------------------ |
| Snippets added in Dupin                 | `snippets` namespace, one record per snippet                                 | Encrypted                                                        | `snippets`, last writer wins, when sync is on    |
| Saved snapshots                         | `snapshots` namespace, one record per snapshot                               | Encrypted                                                        | Never                                            |
| Clipboard history                       | The bundled clipboard history package's namespace                            | Encrypted                                                        | Opt-in, when clipboard sync ships                |
| An extension's stored data              | `ext-u-…` or `ext-b-…`, its own namespace                                    | Encrypted                                                        | Only with `storage.sync`, when it ships          |
| Usage history (picks and queries)       | `usage` namespace, one record per device                                     | Encrypted                                                        | `usage`, per device, when sync is on             |
| Settings edits over a read-only base    | `settings` (shared keys) and `settings-local` namespaces, one record per key | Encrypted                                                        | `settings` only, last writer wins, when it ships |
| Extension grants and switches           | `extension-grants` namespace, one record per package                         | Encrypted                                                        | Never                                            |
| Installed packages from Git             | `extensions` namespace, one record per package                               | Encrypted                                                        | `extensions`, last writer wins, when it ships    |
| Installed packages from a folder        | `extensions-local` namespace, one record per package                         | Encrypted                                                        | Never                                            |
| `config.jsonc`, `extension-grants.toml` | Dupin's config folder                                                        | Plain JSONC and TOML: the user's own files, often written by Nix | Never                                            |
| The data key                            | The Keychain (see [The data key](#the-data-key))                             | Keychain item                                                    | Never                                            |
| `storage.state`                         | Beside `storage/`                                                            | Sealed under the data key                                        | Never                                            |
| `sync.json`                             | Beside `storage/`, while sync is on                                          | Plain JSON: the sync folder, vault ID and key epoch, no key      | Never                                            |

<details>
<summary>Files in the clear that hold no user data</summary>

- `~/Library/Logs/Dupin/dupin.log`: startup issues, updates and failures by kind. It never logs what you typed, result titles or paths, clipboard contents or snippet text; an extension's failure is logged by its code and line only, since its message text comes from the extension.
- `~/Library/Logs/Dupin/crash-<time>-<pid>.txt`: written when Dupin panics, with its version, the macOS version, the thread, the panic message and where it was raised, a backtrace, and the last 20 lines of `dupin.log`. Only the 10 newest are kept. A report never leaves your Mac on its own: [telemetry](./telemetry.md) doesn't send it, so attach it to a [bug report](https://github.com/dupinapp/dupin/issues/new?template=bug_report.yml) yourself. The panic message can name what Dupin was handling, so read the report before you share it.
- `~/Library/Caches/Dupin/calculator` (or `$XDG_CACHE_HOME/dupin/calculator`): the European Central Bank's published exchange rates and when they were last fetched.
- `welcomed`, an empty marker recording that the welcome was shown, and any example shaders that Settings copies into the config folder.
- `copy-staging/`, while a copy is in progress: links to the destination's staging folder, removed when the copy finishes or on the next launch. The copied file itself goes to its destination as it would without Dupin.
- An update download in a hidden `.Dupin-update-` folder beside the app, the extensions folder's package code, and the control socket in the per-user temporary folder.

</details>

## The data key

A single random 256-bit data key protects every namespace. On macOS, it is stored as a Keychain item (service `app.dupin.Dupin.storage`, account `data-key`) that is never synchronized.

<details>
<summary>Security details</summary>

A `KeyProvider` supplies the key and creates it only if none exists. A locked or inaccessible key store is reported as an error and never answered with a new key that would orphan existing data.

- **macOS:** a generic password item (service `app.dupin.Dupin.storage`, account `data-key`), never synchronized. Builds with the data protection keychain entitlement store it there as accessible after first unlock, on this device only. Builds without that entitlement (ad hoc and Developer ID builds without a provisioning profile) fall back to the login keychain, which ignores the accessibility class and restricts access to the app that created the item, so a differently signed build may prompt for your login password before reading the key.
- **Linux and others:** `FileKey`, a `0600` file placed at `storage.key` beside `storage/` (never inside it, since every entry under `storage/` is a namespace). Dupin refuses to read it if other users have read permission. This is weaker than a system key store: anyone who can read the file, or a backup containing it alongside the data, can decrypt everything.
- **Tests and fixtures** use an in-memory key and never touch the real Keychain. A test that invokes the `dupin` executable (such as `dupin ext install`) sets `DUPIN_DEBUG_STORAGE_KEY_FILE` to a `FileKey` of its own, which only debug builds read; release builds always use the Keychain.

</details>

## Extension namespaces

Each extension stores its data in a dedicated namespace, `ext-u-<hash>` for a user-installed package and `ext-b-<hash>` for a bundled one, bounded by Dupin's limits (64 MiB, 10,000 records, 1 MiB per record, 3,650 days).

<details>
<summary>How it works</summary>

The broker bridge names each namespace using the first 160 bits of SHA-256 over the origin and package ID. Native features use plain names without the `ext-` prefix, so native and extension namespaces never collide; neither do two packages, nor a user's copy of a bundled package and the bundled package itself, even when unmodified.

Each namespace opens with the quota and retention declared by the package (capped by the limits above) and stays open while Dupin runs. A sweeper enforces retention hourly, and every request also enforces it before running. Revoking `storage` keeps the namespace intact. `Bridge::delete_data`, called by **Delete Data** in Settings, `dupin ext remove` and a fresh `dupin ext install` of the same name, discards the namespace: it waits for in-flight requests to finish, and any request that opened the namespace beforehand fails rather than writing to it.

</details>

## Built-in namespaces

Each native feature opens its namespace using the name assigned in the [sync design](../design/sync.md#what-syncs), so sync can later carry its records without a migration. All native and extension namespaces share the launcher's single `Storage` instance, so they all follow one device clock.

| Namespace                        | Holds                                                                | Syncs                                                    |
| -------------------------------- | -------------------------------------------------------------------- | -------------------------------------------------------- |
| `snippets`                       | [Snippets](./snippets.md) you add in Dupin                           | `lww` when [sync](./sync.md) is on                       |
| `settings`, `settings-local`     | What [Settings](./settings.md) saves over a read-only `config.jsonc` | `settings` `lww` when sync is on; `settings-local` never |
| `snapshots`                      | [Saved snapshots](./snapshots.md)                                    | Never                                                    |
| `extension-grants`               | The [capability broker](../capability-broker.md)'s local grants      | Never                                                    |
| `extensions`, `extensions-local` | The installed extensions list `dupin ext install` keeps              | `extensions` when sync ships; `extensions-local` never   |
| `usage`                          | Usage history, the ranking log, one record per device                | `per_device` when [sync](./sync.md) is on                |

<details>
<summary>Namespace details</summary>

- **`snippets`**: one record per snippet upserted under its keyword, holding `{ keyword, name, text }`. Records whose keyword does not match their ID are ignored. Its limits accommodate every snippet Dupin lists (10,000), and writes use `upsert_within_limits`, so storing one snippet never evicts another. Dupin opens it on a worker thread at launch only if the directory exists, so the data key is first read when you store a snippet; a failure to open it is reported in the panel and retried on the next edit, never resolved by deleting data. When [sync](./sync.md) is on, it syncs `lww`: records are sealed under the vault key, and snippets changed on another Mac are reloaded after each sync pass.
- **`settings`** and **`settings-local`**: one record per top-level key upserted under that key, holding `{ key, value }`. Keys shared across Macs (`dupin_core::config::is_shared`, such as `theme`, `file_limit` and web searches) go to `settings`, which syncs `lww` while [sync](./sync.md) is on; every other key, including any added later, goes to `settings-local`, which never leaves the Mac. Records whose key does not match their ID are ignored. The launcher's settings worker owns both namespaces while running and reads them at launch only if they exist; other processes (such as `dupin ext install` or `dupin mcp`) ask the running launcher instead (`ConfigOverlay` over the control socket). If opening them fails, stored keys are left untouched, Settings shows the problem and saves are refused until they can be opened.
- **`snapshots`**: one record per snapshot upserted under its ID, holding the snapshot as shown on the Snapshots page. Records whose ID does not match are ignored. It enforces the feature's own limits (100 snapshots, 512 KiB each, 8 MiB in all) and writes with `upsert_within_limits`, so a full store refuses new saves rather than evicting existing ones. One store per process owns it, accessed by the snapshot writer's thread and the `snap` keyword's worker. It opens only when the directory exists; a failure to open is shown on every Settings page (including Snapshots) and retried on the next save. It never syncs.
- **`extension-grants`** keeps one record per package with local decisions. It holds the on/off choice, scope approvals or revocations, picked paths and any [blocked build digests](./extension-distribution.md#blocking-a-build-on-this-mac). The launcher reads it on a dedicated thread and retries a failed read when the panel opens or Settings regains focus. If a record fails authentication, belongs to another package or cannot be decoded, Dupin preserves it and withholds all grants, including bundled ones. Restore the damaged records from a trusted backup with Dupin closed. Removing an individual package keeps its blocks. Writes use `upsert_within_limits` (10,000 packages, 1 MiB each) so one decision cannot evict another. This namespace never syncs.
- **`extensions`** and **`extensions-local`**: one record per package upserted under its name, holding `{ name, source, ref, commit, content_hash, installed_at, version, keyword, requested }`. Packages installed from Git go into `extensions`; packages copied from a folder (whose path means nothing on another Mac) go into `extensions-local`. Records whose name does not match are ignored. If a record cannot be read or was sealed under a different key, the list is treated as unreadable and every folder in the extensions folder stays off. Each namespace holds at most 256 packages in 192 KiB so the whole list fits in one control message, and writes use `upsert_within_limits`, since an evicted entry would let its folder run unchecked. `extensions` syncs when sync ships; `extensions-local` never does.
- **`usage`**: one record per device, keyed by device ID, recording what this Mac opened, how often, its latest ten visits and the queries it was picked for. Ranking adds every device's record together. Paths under the home folder are stored relative to it. The sync worker opens it at launch only when it exists, so a Mac with nothing recorded first reads the data key on its first pick; an older `history.json` is migrated into it and removed. It syncs `per_device` when [sync](./sync.md) is on.

</details>

<details>
<summary>Who opens the extension namespaces</summary>

The launcher owns `extension-grants`, `extensions` and `extensions-local` from when it first opens them until it quits. `dupin ext` opens them directly only when the launcher is not holding them, opening and closing them per operation so a launcher starting in the meantime can take over. While the launcher holds them, `dupin ext` detects that they are busy and sends requests over the control socket (`extension_lock_get`, `extension_lock_set`, `extension_grants_forget`, `extension_grants_list`), just as it asks the launcher to delete a removed package's data. `extensions.lock.guard`, an empty file beside `storage/`, still serializes `dupin ext` commands one at a time.

</details>

## Threat model

Encryption at rest protects stored data from other user accounts on your Mac, from backups and synced copies of the data directory that lack the Keychain, and from a lost or stolen disk, while also rejecting tampered files. It does not protect against code running as the same user.

<details>
<summary>Security details</summary>

Encryption at rest also detects tampering: a modified, truncated, swapped or renamed file is rejected rather than read.

It does not protect against code running as the same user. Anything that can read the Keychain item, or that runs inside Dupin, can read all stored data. File sizes and modification times are not hidden, so blob sizes and last-modified times are visible to anyone who can list the directory. Record names are random or keyed hashes, revealing neither when a record was stored nor its logical key. The device ID in each record file is not a secret.

Deleting a record replaces its file with a tombstone and then removes the tombstone without overwriting the old contents, since without the key the remains are ciphertext. Dupin zeroizes plaintext buffers it owns once used: serialized JSON, blob contents passed to `put`, decrypted bodies and blobs, and key material. Values handed to callers (such as a parsed JSON record or a blob returned for display) are the caller's responsibility to clear, and copies made by the operating system, allocator or Core Foundation are outside Dupin's reach. Zeroizing narrows the window that plaintext stays in memory, but it is not a guarantee against memory inspection.

</details>

## Format and internals

These are for contributors and the curious; nothing here needs action.

<details>
<summary>What a namespace holds</summary>

- **Records** are JSON values under a stable 128-bit ID. `put` stores a new record under a random ID; `upsert` stores the record for an owner's logical key, replacing the one stored before. The ID comes from the key through a keyed hash (`key_id`), so the key itself is never written. Every write is a new version stamped by the device's hybrid logical clock, and the record keeps the wall-clock time it was first stored, across replacements. `list` pages newest version first, with a `before` cursor (the last record's stamp and ID, which stays valid if that record is replaced or deleted), and returns at most 200 records a page.
- **Blobs** are byte strings stored beside a record: an image, a file snapshot, a video. A blob is named by a keyed hash of its contents, so the same image copied twice is stored once and kept until no record refers to it. `put` returns a handle per blob; `read_blob` takes the handle and returns the bytes.
- **Deleting** a record writes a tombstone version in its place, and **clearing** a namespace writes a clear marker that every older version falls under. A namespace that does not sync drops the tombstone or marker as soon as it is durable, so nothing is left behind; if Dupin stops in between, the next open finishes the job.
- **Limits** apply per namespace: maximum age (any duration, or forever), maximum entries, maximum total bytes and maximum bytes per item. An item over its limit is refused whole, never truncated. Local records age from when they were first stored. Synced records age from the wall time of the winning version. Both are kept at the exact age limit. The entry and byte limits remove the oldest versions first. Retention deletes files outright and never writes tombstones. Limits apply when the namespace opens, after every `put` and when they change; the owner also runs a `Sweeper` thread that applies them periodically, so entries age out even while nothing is being written. Hard ceilings (100,000 entries, 512 MiB per item, 16 GiB per namespace) bound what any owner can request.

`put` makes room for a new record by deleting the oldest ones. `put_within_limits` returns `QuotaExceeded` when there is no room. Extensions use `put_evicting`, which behaves like `put_within_limits` unless the extension supplies an ordered list of versions it can discard. The store checks space and writes under one lock, so concurrent writers cannot exceed the limits together. It counts shared blobs once, skips stale versions and only removes candidates if the new record fits.

Every call blocks on file I/O and must run on a worker thread, never the UI thread. A `Store` can be shared between threads; calls on it are serialized. Only one `Store` per namespace can be open at a time, in this process or another, which an advisory lock on the namespace enforces.

</details>

<details>
<summary>On disk</summary>

The host roots the store at `storage/` in Dupin's writable data directory: `~/Library/Application Support/Dupin/storage`, or `$XDG_DATA_HOME/dupin/storage` when that is set. Directories are created `0700` and files `0600`.

```
storage.state  the device's ID and clock, beside storage/ (and storage.key)
storage/<namespace>/
  lock         advisory lock while the namespace is open
  key.check    a known value sealed with the namespace key
  records/     <record id>.rec, the current version of each record
  blobs/       <keyed hash>.blob, one file per distinct blob
  tmp/         writes in progress
```

The format is version 2, designed so that [sync between Macs](../design/sync.md#required-changes-to-dupin-storage) can later copy these files into a shared folder without a migration. Every sealed file starts with its magic, the format version and a plaintext **key tag** naming the key that sealed it (either the device's data key or a sync vault's ID and key epoch). The tag is also authenticated.

Keys are derived with HKDF-SHA256 (salt `dupin-storage v2`) from the key named by the tag, with info specifying the purpose, key source and namespace: a sealing key, a blob-naming key, a blob-nonce key, a name key for logical record keys, and a namespace ID (the name a synced folder would know the namespace by). Local directories keep the plain namespace name.

- **Records** are sealed under a fresh random 192-bit nonce. A record file holds the ID of the device that wrote the version in plaintext, followed by a sealed header (version stamp, creation time, tombstone flag, body length, referenced blobs and, for an upserted record, the owner's logical key, so re-sealing under another key can recompute its ID), and then the sealed JSON body (omitted for tombstones). Opening a namespace reads only the headers. The associated data authenticates the format version, key tag, namespace ID, origin device and record ID, and the body is bound to its header; it names the record's identity rather than the directory it sits in. A file renamed, moved to another namespace or rolled into another record's place fails to open.
- **Blobs** are named by a keyed hash of their contents and sealed under a nonce derived from that hash with the blob-nonce key, so identical content always seals to identical bytes. Their associated data authenticates the key tag, namespace ID and hash.
- **Version stamps** consist of the device's hybrid logical clock (Unix milliseconds in the upper 48 bits, a counter in the lower 16) and its device ID to break ties. A write's stamp is always later than every stamp the device has written or found on disk, even if the wall clock moves backwards.
- **`storage.state`** sits beside the storage root, never inside it, so every entry under `storage/` remains a namespace. It is sealed under the data key and holds the clock (saved before each stamp is used) and a random 128-bit device ID. When the host supplies the machine's hardware identity, the state also keeps a hash of it; a data directory moved to different hardware mints a new device ID and remembers the previous one. Opening a namespace also advances the clock past every stamp the namespace holds. The state is read only after a namespace's key check passes. That check also passes for a new namespace, so it proves nothing about the key; a state that fails to open is replaced with a new device ID only when no namespace holds data the key cannot open, and either some namespace's check or record opens or no namespace holds files this version cannot judge. Otherwise, opening reports a wrong key and preserves the state for the key it was sealed under. A state in a newer format is never replaced: every open reports that the data was written by a newer version, and nothing is modified.

Header fields unknown to this version are ignored, and files in a newer format or tagged with a key this device does not hold are skipped: left untouched on disk, omitted from listings and counted in the open report. While any record is skipped, every blob present when the namespace opened is retained even after no record of this key references it, since a skipped record's blobs cannot be distinguished from this key's; retained blobs are still shared by new records and count towards the namespace's byte limit. A blob newly written while the namespace is open is removed as usual once nothing references it.

</details>

<details>
<summary>Crash safety and damaged files</summary>

Every write goes to `tmp/`, is flushed, and is then renamed into place with the directory flushed, so a crash leaves either the old state or the new one. There is no separate index to fall out of sync: the record files are the index. Opening a namespace deletes leftover temporary files, records that fail authentication or have lost a blob, and unreferenced blobs. A damaged record is dropped on its own while the rest stay readable.

Before anything is deleted as damaged, the key must be confirmed: either the namespace's `key.check` (tagged like every other file) opens, or, if that file is missing or damaged, at least one record opens and the check is rewritten. A `key.check` in a newer format or tagged with a key this device does not hold is never judged or replaced: records alone confirm the key, and a namespace holding only files this version cannot read opens without deleting anything. A wrong or missing key therefore reports an error and leaves every file untouched; the owner can then discard the namespace deliberately. Read and permission errors are also reported as errors, never mistaken for damage. A blob discovered to be damaged when read is dropped along with the records referencing it, allowing the next copy of the same content to be stored afresh.

</details>

<details>
<summary>Synced namespaces</summary>

A namespace that [syncs between Macs](../design/sync.md) is opened with `Storage::open_synced` and a `VaultKey` (one epoch of the sync vault's key) instead of the data key. Its files are then tagged and sealed under keys derived from the vault key, and its namespace ID and record IDs come from the vault key as well, so every Mac in the vault names the same record identically and exporting a version to the folder is a simple byte copy. Opening a namespace re-seals every file sealed under another key the storage holds (the data key or a vault key handed to `Storage::hold_vault_key`). Turning sync on or off for a namespace is therefore a copy rather than a migration: each record keeps its stamp, upserted records move to the ID derived from their logical key under the new key, and anything that fails to open stays on disk, skipped, for a later open. A record upserted by a nightly build from before logical keys were sealed keeps its old ID when re-sealed.

A synced namespace differs from a local one in what it keeps:

- **Tombstones and the clear marker stay**, so other devices learn of the deletion; the sync engine drops a tombstone once every device has acknowledged it.
- **A record whose blob has not arrived** is kept as pending, not listed, and shown once the blob arrives, instead of being deleted as damaged.
- **Age** is measured from the time in the winning version's stamp, so every device expires the same records, and the item limit is at most 64 MiB, so one large item can't stall a sync tool.

The sync engine reads the versions a namespace holds and their sealed files, and imports another device's file only when its stamp is newer than the version held here. An import opens the whole file under the namespace's key first, a blob must hold the content its handle names, a version stamped more than five minutes ahead of the wall clock is held back without moving this device's clock, and a version the namespace's limits would evict at once is never stored.

</details>
