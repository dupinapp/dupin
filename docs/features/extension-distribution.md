# Distributing extensions

An extension is shared as a Git repository. There is no store, hosted index or publishing account: push the package, tag its versions, and add the `dupin-extension` topic so `dupin ext search` lists it. People install it with `dupin ext install`, which never runs code from the package, so commit the entry module Dupin runs.

```sh
dupin ext build .                          # only for a package with npm dependencies
git tag v1.0.0 && git push origin main v1.0.0
dupin ext install github:someone/my-extension   # takes the newest version tag
```

| Step      | Rule                                                                                                                                                                                                                                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Entry     | `dupin.main` is committed: JavaScript or erasable TypeScript as written, or the bundle a build made. The `--bundle` scaffold's workflow commits the bundle for you. A [shader pack](./shaders.md#sharing-shaders) has no entry; commit each `.wgsl` file it lists. |
| Versions  | Tags such as `v1.2.3` or `1.2.3`. Without one, an install takes the default branch.                                                                                                                                                                                |
| Discovery | The `dupin-extension` GitHub topic; [`dupin ext new`](./extension-testing.md#creating-a-package) also writes `"keywords": ["dupin-extension"]`.                                                                                                                    |
| Size      | At most 1,024 files, 4 MiB per file and 16 MiB in all; see [What an install checks](#what-an-install-checks).                                                                                                                                                      |

The installer reads the package as the [extension platform design](../design/extension-platform.md#packaging-and-distribution) describes it.

## Building a bundle

`dupin ext build <dir> [--sourcemap]` bundles a package with `source` and its npm dependencies into a single ES module at `dupin.main` using [Rolldown](https://rolldown.rs). A package without `source` runs as written (JavaScript or TypeScript) and needs no build; `build` only validates it.

Start a package that uses npm packages with the `--bundle` scaffold. It pins Rolldown, writes the configuration, and adds a workflow that rebuilds `dist/main.js` and commits it when a push to `main` changes its sources ([The `--bundle` scaffold](./extension-testing.md#creating-a-package)). [`examples/extensions/change-case`](../../examples/extensions/change-case) is an example with a single dependency.

```sh
dupin ext new my-extension --bundle
cd my-extension
bun add some-package    # then import it from src/main.ts
dupin ext build .
```

To convert an existing package, add `"source": "src/main.ts"` to `package.json`, point `dupin.main` at a JavaScript file such as `dist/main.js`, add Rolldown with `bun add -d rolldown` (or `pnpm add -D rolldown`), and run `dupin ext build .`. It needs no Rolldown configuration file: without one, it uses the built-in default from the scaffold. To rebuild in CI, copy the scaffold's `rolldown.config.ts` and `.github/workflows/build.yml` too, since the workflow runs Rolldown without Dupin. That workflow expects Bun and a committed `bun.lock`, watches `src/`, and commits `dist/main.js`; if you use pnpm or another layout, adapt its install steps and paths.

Dupin uses the package's `node_modules/.bin/rolldown`, or falls back to `rolldown` on `PATH`. It never downloads Rolldown; if neither is found, the build fails and explains how to install it. Rolldown's CLI runs on Node.js.

<details>
<summary>Configuration</summary>

The build uses the package's `rolldown.config.*` (created by the `--bundle` scaffold), or Dupin's built-in equivalent if none is present. A `rolldown.config.js` or `.mjs` is refused because the launcher loads every `.js` and `.mjs` file in the package as extension code; use `.ts`, `.mts`, `.cts` or `.cjs`. `dupin ext build` overrides only the output file and, with `--sourcemap`, a linked `<main>.map`.

The configuration produces a single ES module for `platform: "neutral"` with dynamic imports inlined and no extra chunks, keeps `dupin` as the only external import, and reads each dependency's `module` or `main` field. The package is then verified with the launcher's loader, the same check as `dupin ext check`, validating the manifest in full, compiling and linking the bundle, and running its top-level code.

</details>

<details>
<summary>What fails a build</summary>

A dependency that imports a Node built-in (`fs`, `net`, `child_process` and the rest, with or without `node:`) via `import`, `import()` or `require` fails the build, naming the importing file. The configuration's resolver hook blocks it before Rolldown would leave it as an external import, since the guest has no Node built-ins. Any other import Rolldown can't resolve, such as an uninstalled dependency, fails the build too. A failed build or check restores the previous `dupin.main`.

</details>

## Installing from a source

`dupin ext install` takes a `github:` repository, any Git URL or a local folder; [Extensions](./extensions.md#installing-and-updating) lists the commands.

| Source                                                     | Ref                                                             | Needs   |
| ---------------------------------------------------------- | --------------------------------------------------------------- | ------- |
| `github:owner/repo`                                        | `@tag`, `@branch` or `@<full SHA>`; else the newest version tag | Nothing |
| `https://`, `ssh://` or `file://` URL, or `user@host:path` | The same                                                        | Git     |
| A folder, such as `./word-count`                           | None: it is copied as it is now                                 | Nothing |

> [!NOTE]
> A URL can't carry a password or token, which would end up in the installed extensions list; let Git supply it from a credential helper or an SSH key.

<details>
<summary>How refs resolve</summary>

Without a ref, Dupin installs the highest version tag (`v1.2.3` or `1.2.3`; pre-releases rank below their release, and `rc.10` ranks above `rc.9`), or the default branch when the repository has no version tag. A commit must be specified by its full SHA and must belong to the repository itself: on a branch or tag of a Git source, or on the default branch or a tag of a `github:` source (since GitHub serves commits pushed to any fork through the parent repository). `dupin ext sync` also resolves the locked commit from the branch or tag it was installed from, so packages installed from non-default branches restore cleanly. Refs such as `refs/pull/1/head` (someone else's proposed commit) are refused.

</details>

<details>
<summary>How each source is fetched</summary>

Installing never runs code from the package, and there is no package manager, install script or build step. `dupin ext update` and `dupin ext sync` fetch the same way.

- **`github:`** needs no developer tools. Dupin queries GitHub's REST API to resolve the ref to a commit, downloads GitHub's tarball for that exact commit using macOS system curl (`/usr/bin/curl`, ignoring `~/.curlrc`), and unpacks it directly. Every file must match the commit's tree fetched from the API first (the same path, mode, size and Git blob ID), so packages lock identically to Git installs. Any file that `.gitattributes` excludes from archives (`export-ignore`) or rewrites (`export-subst`, line endings) fails the install, as does a Git LFS file when the repository's "Include Git LFS objects in archives" setting is enabled (because the archive contains the object whereas the commit contains its pointer). If `GITHUB_TOKEN` (or `GH_TOKEN`) is set, Dupin sends it to the API for private repositories or a higher rate limit than GitHub's 60 requests per hour; it is never required and never sent to the archive host.
- **A Git URL** runs `git` to fetch the single commit into a scratch repository, and Dupin reads that commit's files directly without checking anything out, so hooks, filters, Git LFS and submodules never run. If Git is missing, the install fails with a message instead of invoking `/usr/bin/git`, which on a Mac without the Command Line Tools would pop up the installer dialog.
- **A folder** needs neither. It skips `.git` and its top-level `node_modules`.

</details>

### What an install checks

Before placing anything, Dupin checks that:

- `package.json` has a valid `dupin` key and `name`;
- `dupin.main` (default `main.js`) is a `.js`, `.mjs`, `.ts`, `.mts` or `.tsx` file in the package, not a declaration file. A JSX entry, or a build output that isn't committed, fails with a hint to build and commit it;
- there are no symbolic links, submodules or `.git` folders, and no two names that differ only in case;
- there are at most 1,024 files, 4 MiB per file and 16 MiB in all, with paths up to 512 bytes and 16 folders deep. A fetch or download exceeding 64 MiB is aborted before it finishes, and a tarball whose entries aren't plain files and folders inside its single top-level folder is refused;
- the keyword isn't already used by a built-in command, a web search keyword or another folder in the extensions folder;
- if a folder with the package's name already exists, it was installed by `dupin ext install` from the same source. Grants belong to that source, so installing a different package under an existing name fails until you remove the old one.

<details>
<summary>How it is placed</summary>

The package is written into a hidden folder beside the others and then renamed into place, swapping with the previous copy on an update, so a running Dupin sees the old package or the new one and never half of either. It runs once the [extensions folder](./extensions.md#turning-them-on) is on, like any other folder there. Two commands that change extensions at the same time run one after the other.

</details>

## Installing an exact package

```sh
dupin ext install github:someone/dupin-word-count@0123456789abcdef0123456789abcdef01234567 \
  --expect-name word-count --expect-content-hash blake3:…
```

Both options go together, in either order. Dupin checks the fetched package's `name` and [content hash](#the-installed-extensions-list) before it places the folder or changes the installed extensions list, and fails without doing either if one differs.

## Locking and restoring

`scripts/extension-lock.nu`, run from a clone of this repository, writes the pins of your installed Git and GitHub extensions to a file you can keep in your dotfiles, and installs them on another Mac.

```sh
./scripts/extension-lock.nu export extensions.lock.json          # refuses to replace a file
./scripts/extension-lock.nu restore extensions.lock.json         # preview; fetches nothing
./scripts/extension-lock.nu restore extensions.lock.json --apply # dupin ext install, at each locked commit
```

The lock holds each package's `name`, `source`, `commit` and `content_hash`, and for a `github:` package the GitHub IDs of its repository and owner. It holds nothing else: no grants, switches, preferences or stored data. A restored extension starts off, like any new install.

```json
{
	"version": 1,
	"extensions": [
		{
			"name": "word-count",
			"source": "github:someone/dupin-word-count",
			"commit": "0123456789abcdef0123456789abcdef01234567",
			"content_hash": "blake3:…",
			"github": { "repository": 123456789, "owner": 1234567 }
		}
	]
}
```

- Restore only adds missing packages. A package installed under the same name with another source, commit or content, or from the same source under another name, is reported and left alone, and the command exits non-zero. For a missing or modified one, use `dupin ext sync`.
- Restore runs `dupin ext install` with `--expect-name` and `--expect-content-hash`, so a package that doesn't match the lock is never installed.
- If GitHub reports another repository or owner ID than the lock records, for example because the name was deleted and registered again, restore removes what it has just installed. Other Git sources have no such ID, so only the commit and content are checked.
- One package that fails doesn't stop the rest. Restore ends with the name and reason of each one it couldn't restore.
- Export refuses to write when two installed packages come from one source.
- A lock holds only `github:`, HTTPS and SSH sources. Folder installs, `file://` repositories, HTTPS URLs with a user name and packages whose name starts with `-` are left out. Packages [declared with Nix](./extensions.md#declaring-them-with-nix) are already pinned by your flake and aren't listed.
- [As with any commit](#installing-from-a-source), a GitHub commit must be on the default branch or a tag to be installed again.
- The file names your sources, private repositories included.

## Finding packages

`dupin ext search [QUERY]` lists the public GitHub repositories with the [`dupin-extension` topic](https://github.com/topics/dupin-extension), most stars first, through GitHub's search API. Words after `search` narrow it, as GitHub's repository search reads them:

```sh
dupin ext search            # every tagged repository, the 20 with the most stars
dupin ext search clipboard  # those that also match "clipboard"
```

Each listing shows the repository's owner and name, description, stars, the date of its last push, what its `package.json` on the default branch declares (title, version, name, keyword and requested capability scopes) and the exact `dupin ext install github:owner/repo` command to install it. `--json` returns the same listing with `"reviewed": false`.

> [!NOTE]
> Listings are not reviewed: anyone can add the topic. The [capability broker](./extension-permissions.md), not a review, decides what a package can reach, and installing asks nothing on your behalf: you choose what to grant when you turn it on. The listing reads the default branch, whereas installing without a ref takes the newest version tag, so check the scopes `dupin ext install` reports.

<details>
<summary>Security details</summary>

Searching never installs anything. Dupin treats everything GitHub and the repositories send as untrusted text: control characters, terminal escape sequences and bidirectional or invisible formatting characters are stripped, each field is constrained to a single line of bounded length, and any `package.json` larger than 64 KiB is ignored. A repository GitHub returns without the topic, or with a name `dupin ext install` wouldn't accept, is omitted.

The search uses macOS system curl, just like a `github:` install. GitHub allows 10 searches per minute without a token; if `GITHUB_TOKEN` (or `GH_TOKEN`) is set, Dupin sends it to the API host for a higher limit and never prints it. Each `package.json` is fetched from `raw.githubusercontent.com` without the token.

</details>

## Previewing an update

Run `dupin ext update weather --dry-run` to fetch and validate a candidate for the installed package `weather`. The preview names the candidate's version, ref, commit and content hash. Dupin checks the installed files against the pin, then compares the two declarations without installing the candidate or changing any grants. If the installed files are missing or modified, the comparison fails.

The preview lists added and dropped keys. For a key present in both versions it reports wider access, narrower access or a replacement when neither scope covers the other. For example, adding POST to an origin that allowed only GET widens its scope. Changing the directory behind a named file scope can replace it.

The preview reports a change of source identity separately. It cannot predict which grants carry over. The broker checks the source, sandbox policy and revision when the package loads. The content hash identifies the candidate you inspected. A later `dupin ext update weather` resolves the source again and may find a different revision.

## Blocking a build on this Mac

If an update looks wrong, open **Settings → Extensions**, choose the installed extension and select **Block This Build**. Dupin stops that build, cancels pending requests and clears its local approvals. Previously sent data and completed actions cannot be recalled. Use **Delete Data** separately to remove saved extension data.

The block follows the package name and the full digest of its manifest and modules. Settings shows the first twelve digits to help you identify it. Changing a tag, moving the source or removing and reinstalling identical files leaves the block in place. Editing the files produces a different build, even if the version number stays the same.

Install a known good build and review its permissions as usual. To use the blocked build again, choose **Unblock This Build** and turn it on separately. Blocking works offline and applies only to this Mac.

## The installed extensions list

Dupin pins what `dupin ext install` placed in its [encrypted storage](./storage.md#built-in-namespaces), one record per package. `dupin ext list` shows it. At most 256 packages can be installed.

| Namespace          | Holds                                                                    |
| ------------------ | ------------------------------------------------------------------------ |
| `extensions`       | A package from GitHub or Git.                                            |
| `extensions-local` | A package copied from a folder, whose path means nothing on another Mac. |

```json
{
	"name": "word-count",
	"source": "github:someone/dupin-word-count",
	"github": { "repository": 91, "owner": 12 },
	"ref": "v1.2.0",
	"commit": "0123456789abcdef0123456789abcdef01234567",
	"content_hash": "blake3:…",
	"installed_at": "2026-11-23T09:00:00Z",
	"version": "1.2.0",
	"keyword": "wc",
	"requested": ["http:https://api.example.com"]
}
```

`content_hash` covers every file's path, executable bit and bytes. `requested` lists the scopes `dupin.capabilities` declares, named as the [capability broker](../capability-broker.md) names grants: an `http` entry for `https://api.example.com` requests `http:https://api.example.com`, a `files` entry named `notes` requests `files:notes`, and `"clipboard": ["write"]` requests `clipboard:write`. A declaration the broker rejects aborts the install.

Settings → Extensions shows packages in this list with their version, source, ref, commit and install time. Check for Updates resolves the latest published version without changing the installed package. Update replaces one package or all packages through the same installer as `dupin ext update`. Bundled extensions and folders outside this list aren't managed by these controls.

> [!NOTE]
> Reproducing a set of extensions on another Mac waits for [sync](../design/sync.md#extensions), which will carry the `extensions` records and reinstall each package from its pinned commit.

<details>
<summary>Why it is encrypted, and who writes it</summary>

A source may name a private repository or a local folder, so the list is never written in plaintext. While Dupin is running, it holds the list and `dupin ext` communicates with it over the control socket to read or update it; otherwise, the command opens the list directly.

</details>

<details>
<summary>Grants and updates</summary>

For a `github:` install, Dupin reads the [repository and owner IDs](https://docs.github.com/en/rest/repos/repos#get-a-repository) before and after downloading the pinned commit. The IDs identify a repository and its owner, not the author of each change. An [ownership transfer](https://docs.github.com/en/repositories/creating-and-managing-repositories/transferring-a-repository) or a replacement repository requires fresh approval, even if the files match. If either ID changes during the download, installation stops. Sync refuses to replace an existing pin with a different owner or repository.

Other Git URLs give Dupin no verified owner ID. A different commit requires fresh approval, even if it contains identical files. A folder install uses the source path. For a loose folder, you control who can edit it. A manifest cannot establish its publisher. Dupin checks identities when fetching a package and makes no periodic requests to check for ownership changes.

The broker stores grants separately in the `extension-grants` namespace. Within the same source and sandbox policy, a new revision needs fresh approval for commands, scripts, HTTP, local data available alongside HTTP, and any new or wider scope. Other grants carry over within the new limits. Dupin forgets grants for removed scopes. Saved [`storage`](./extension-permissions.md#storage) data is kept, and allowing `storage` again lets the new revision read it, even from a new publisher. Settings says so, and **Delete Data** there removes it from this Mac. If the extension syncs, allowing `storage:sync` brings back what your other Macs still hold. See [Asking for more](./extension-permissions.md#asking-for-more). `dupin ext update` lists added and dropped scopes. `dupin ext remove` forgets the package's grants too, as does installing a name that wasn't already installed, so a package never inherits permissions from an earlier package of the same name. While Dupin is running, the command asks it to forget them so Dupin neither retains nor writes them back.

</details>

<details>
<summary>Integrity checks</summary>

When Dupin loads the extensions folder, it verifies each listed package against its content hash, rehashing only when the package's files change. A package whose files differ, or that gained a symbolic link, is skipped and shown as **disabled** in Settings → Extensions; if the list can't be read (because the Keychain is locked or it was sealed with another key), every extension stays off and Settings explains why on every page. `dupin ext sync` restores the installed copy. Folders not in the list, such as ones you created yourself, aren't checked.

</details>
