# Releasing

[tagpr](https://github.com/Songmu/tagpr) keeps a release pull request open against `main`. Each push to `main` updates it with the next version in `VERSION`; merging it tags the merge commit. There is no changelog file: the release notes come from [changelogithub](https://github.com/antfu/changelogithub), which groups the Conventional Commits since the previous `v` tag (`changelogithub.config.mjs` skips the moving `nightly` tag). The flake pins it (`nix/changelogithub`); `nix run .#changelogithub -- --dry --to HEAD` previews the notes for the checked-out commit.

Add a `tagpr:minor` or `tagpr:major` label to the release pull request for a bigger bump than a patch, or edit `VERSION` on its branch.

The crates stay at version 0.0.0 and the Nix package reads `VERSION`, so a release doesn't change `Cargo.lock`.

tagpr runs with a token from the release GitHub App rather than `GITHUB_TOKEN`, because pushes and pull requests made with `GITHUB_TOKEN` start no workflows, and the release pull request must report `main`'s required checks ([Branch rules](./development.md#branch-rules)), including CLA, like any other PR. Until the App's secrets are configured, the workflow skips tagpr with a notice pointing here so `main` stays green; once they are configured, failing to mint the App's token fails the workflow.

### Release App

Create a GitHub App owned by the account that owns the repository, named `dupin-release` (the CLA workflow allowlists its `dupin-release[bot]` commits; if you choose another name, change the allowlist in `.github/workflows/cla.yml` to match):

- No webhook and no callback URL; it only mints installation tokens.
- Repository permissions: **Contents** read and write (the release branch, the tag and the release), **Pull requests** read and write (the release pull request and its labels), **Issues** read only (tagpr reads the labels of merged pull requests through the issues API). **Metadata** read only is implied. Nothing else.
- Installable only on this account, and installed on this repository only.

Generate a private key, then set these repository secrets:

| Secret                    | Value                                        |
| ------------------------- | -------------------------------------------- |
| `RELEASE_APP_CLIENT_ID`   | The App's Client ID (from its settings page) |
| `RELEASE_APP_PRIVATE_KEY` | The whole `.pem` private key                 |

## CI

CI runs `nix flake check` on Blacksmith's Apple silicon macOS runners. `.github/actions/setup-nix-cache` installs Nix and its store cache through [`x-ryoppippi/setup-nix`](https://github.com/x-ryoppippi/setup-nix), and a daily workflow garbage-collects the cache.

## Signed builds

The Nix package is unsigned and never updates itself. Release builds come from `scripts/package-app.nu`, which copies the Nix-built `Dupin.app` out of the store (`nix build .#dupin-release`, the only build with the [telemetry](./features/telemetry.md) collector's address compiled in), points its libiconv at the one macOS ships, and writes the channel's version, build number (the commit count) and update feed into `Info.plist`. It then signs the bundle with the Developer ID under the hardened runtime, notarizes and staples it, and writes `Dupin.zip` (used by the updater), `Dupin.dmg` (signed, notarized and stapled, for manual downloads, since opening a zip leaves the app in Downloads, where App Translocation prevents self-updates), and `update.json`.

`.github/workflows/package.yml` runs it for both channels:

- **stable**: merging the tagpr pull request packages the tag, creates its release with changelogithub's notes and uploads the three files to it. `releases/latest/download/update.json` is the stable feed.
- **nightly**: `.github/workflows/nightly.yml` builds `main`, moves the `nightly` tag to it and replaces the files on the `nightly` prerelease. It runs every six hours and on demand. To publish a nightly as soon as a pull request merges, a maintainer can add the `nightly` label before or after the merge; `.github/workflows/nightly-on-merge.yml` then triggers Nightly on `main`.

A scheduled run first executes `just nightly-check` (`scripts/nightly.nu`), which extracts the published nightly's commit from the `+<commit>` suffix of `version` in `update.json` (the update feed offered to installed copies). If `main` is that commit (matched by prefix, since the suffix is abbreviated), the run skips packaging and succeeds with a notice that the nightly is already up to date. If no nightly exists yet, it builds; if `update.json` is missing or names no commit, it builds and logs a warning. Manually triggered runs always build.

Try a signed bundle locally with `./scripts/package-app.nu --channel nightly --identity "Developer ID Application: …"` (add `--notarize` with the notary variables set), or `--identity -` for an ad-hoc signature, which runs but never updates or sends the usage ping.

### Secrets

| Secret                      | Value                                                                                                            |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `DEVELOPER_ID_P12`          | The Developer ID Application certificate and private key exported from Keychain Access as `.p12`, base64-encoded |
| `DEVELOPER_ID_P12_PASSWORD` | The `.p12` export password                                                                                       |
| `NOTARY_KEY`                | The contents of an App Store Connect API key (`.p8`, Developer role)                                             |
| `NOTARY_KEY_ID`             | That key's ID                                                                                                    |
| `NOTARY_ISSUER`             | The App Store Connect issuer ID                                                                                  |

### Homebrew

`packaging/homebrew/Casks` holds the casks for the [`dupinapp/homebrew-tap`](https://github.com/dupinapp/homebrew-tap) repository. `dupin@nightly` always downloads the current nightly. `dupin` pins a version and checksum, so bump both in the tap after a release; both casks declare `auto_updates`, so `brew upgrade` lets the app manage updates for installed copies.
