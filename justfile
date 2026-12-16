mod telemetry
mod website

set lazy
set positional-arguments

rust_checks := "lint-and-test hawk dupin bundled-extension-scopes"
system := `nix eval --impure --raw --expr builtins.currentSystem`

[private]
default:
    @just --list

hawk:
    ./scripts/hawk.nu

build-all: build build-debug website::build

build:
    nix build .#dupin

# Push the app built from this flake's lock to the binary cache
cache-push:
    nix build .#dupin --no-link --print-out-paths | nix run --inputs-from . nixpkgs#cachix -- push ryoppippi

build-debug:
    cargo build -p dupin

run: build
    open result/Applications/Dupin.app

# The website's wasm demos (crates/dupin-web, dupin-web-appearance), one folder each in website/public/demo
web-demo out="website/public/demo":
    ./scripts/web-demo.nu "$1"

# Regenerate website/public/config.schema.json from the Rust `Config` type
config-schema:
    cargo run --locked -p dupin-core --bin generate-config-schema -- website/public/config.schema.json

package channel="nightly" identity="-":
    ./scripts/package-app.nu --channel "$1" --identity "$2"

render: build-debug
    ./scripts/render.nu

docs-images *args: build-debug
    ./scripts/docs-images.nu "$@"

docs-clips *args: build-debug
    ./scripts/docs-images.nu --kind clips "$@"

docs-glass *args: build
    ./scripts/docs-glass.nu "$@"

# The composites images.toml draws from other images, such as the README's hero
docs-composites:
    ./scripts/docs-images.nu --kind composites

footprint: build-debug
    ./scripts/footprint.nu

# Every flake check except the Rust builds, so a new quick check runs here
ci-check:
    #!/usr/bin/env bash
    set -euo pipefail
    checks=()
    for name in $(nix eval --raw .#checks.{{ system }} --apply 'checks: toString (builtins.attrNames checks)'); do
      case " {{ rust_checks }} " in
        *" $name "*) ;;
        *) checks+=(".#checks.{{ system }}.$name") ;;
      esac
    done
    nix build --no-link "${checks[@]}"

# Clippy, tests, Hawk, the release app bundle and the scopes its bundled extensions declare
ci-build:
    nix build --no-link {{ prepend('.#checks.' + system + '.', rust_checks) }}

# The release bundle as a tarball, which keeps the executable bits upload-artifact drops
bundle-archive out="target/Dupin.app.tar.gz": build
    tar -czf {{ quote(out) }} -C result/Applications Dupin.app

# Measure result/Applications/Dupin.app (scripts/size.nu measure)
size-measure *args:
    ./scripts/size.nu measure result/Applications/Dupin.app "$@"

# Compare a size measurement with main's (scripts/size.nu report)
size-report *args:
    ./scripts/size.nu report "$@"

# The tests that start the extension host, natively, since macOS refuses its sandbox inside Nix's
extension-host-test:
    #!/usr/bin/env bash
    set -euo pipefail
    packages=()
    while IFS= read -r crate; do
      packages+=("--package=$crate")
    done < <(git grep -l 'skip_inside_a_sandbox!' -- 'crates/*.rs' | cut -d/ -f2 | sort -u)
    test "${#packages[@]}" -gt 0
    echo "Testing ${packages[*]}"
    DUPIN_REQUIRE_EXTENSION_HOST=1 cargo test --locked "${packages[@]}"

# Compile the workspace's tests without running them
warm-tests:
    cargo test --workspace --no-run --locked

# Build the latency binary of the flake at `flake`, another commit's checkout to record its native baseline
latency-build flake=".":
    nix build "$1#dupin-latency" --out-link result-latency

# Measure keypress latency with `latency-build`'s binary (scripts/latency.nu run)
latency-measure *args:
    ./scripts/latency.nu run --bin result-latency/bin/dupin "$@"

# Download the results of main's build to compare with (scripts/latency.nu fetch-main)
latency-fetch-main *args:
    ./scripts/latency.nu fetch-main "$@"

# Compare latency results with main's (scripts/latency.nu report)
latency-report *args:
    ./scripts/latency.nu report "$@"

# Hold the bundled extensions to native latency (scripts/latency.nu parity)
latency-parity *args:
    ./scripts/latency.nu parity "$@"

search-quality-build:
    nix build .#dupin-search-quality --out-link result-search-quality

# Run the search-quality cases with `search-quality-build`'s binary (scripts/search-quality.nu run)
search-quality-measure *args:
    ./scripts/search-quality.nu run --bin result-search-quality/bin/dupin-search-quality "$@"

# Compare search-quality results with main's (scripts/search-quality.nu report)
search-quality-report *args:
    ./scripts/search-quality.nu report "$@"

# Drive a built Dupin.app with agent-desktop (scripts/e2e.nu run)
e2e app *args:
    ./scripts/e2e.nu run "$@"

# Whether the nightly at `repo` was already built from `head` (scripts/nightly.nu)
nightly-check repo head:
    ./scripts/nightly.nu "$@"

# Sign, notarize and package a release; needs the Developer ID identity and NOTARY_KEY_*
package-release channel:
    ./scripts/package-app.nu --channel "$1" --notarize

formatter:
    nix build --no-link .#formatter.{{ system }}

fmt:
    nix fmt

# Bring Cargo.lock and nix/cargo-vendor.nix in step with the Rune rev Cargo.toml pins
update-rune:
    ./scripts/update-rune.nu

# Create or update the live rulesets and Actions policies to match .github (scripts/repo-rules.nu apply)
repo-rules-apply *args:
    ./scripts/repo-rules.nu apply "$@"

# Show how the live rulesets and Actions policies differ from .github (scripts/repo-rules.nu diff)
repo-rules-diff *args:
    ./scripts/repo-rules.nu diff "$@"

# Hold a pull request title to Conventional Commits (scripts/commit-title.nu title)
pr-title-check title:
    ./scripts/commit-title.nu title -- "$1"

# Rewrite a pull request's title where a fix is certain (scripts/pr-text.nu fix-title)
pr-title-fix number title:
    #!/usr/bin/env bash
    set -euo pipefail
    fixed="$(./scripts/pr-text.nu fix-title -- "$2")"
    if [ "$fixed" != "$2" ]; then
        gh pr edit "$1" --title "$fixed"
    fi

# Hold a pull request body to the pull request template (scripts/pr-text.nu check-body)
pr-body-check body:
    ./scripts/pr-text.nu check-body -- "$1"
