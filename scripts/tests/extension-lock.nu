#!/usr/bin/env nix
#! nix shell --inputs-from ../.. nixpkgs#nushell --command nu --no-config-file

use std/assert
use dupin-stub.nu [calls stub]

const SCRIPT = path self ../extension-lock.nu
const COMMIT = "0123456789abcdef0123456789abcdef01234567"
const HASH = "blake3:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

def package [name: string, source: string, extra: record = {}]: nothing -> record {
    {
        name: $name
        source: $source
        commit: $COMMIT
        content_hash: $HASH
        state: "installed"
        granted: ["query"]
        requested: ["query"]
    } | merge $extra
}

def --wrapped invoke [...args: string]: nothing -> record {
    ^$nu.current-exe --no-config-file $SCRIPT ...$args | complete
}

def replies [state: path, packages: list<any>, install: record = {}] {
    {
        "ext list": {packages: $packages}
        "ext remove": {removed: "word-count"}
        install: $install
    } | to json | save --force ($state | path join replies.json)
    rm --force ($state | path join calls)
}

def --wrapped refused [message: string, ...args: string] {
    let result = invoke ...$args
    assert not equal $result.exit_code 0 $message
    assert not ($result.stderr =~ 'extension-lock\.nu:') $result.stderr
    assert str contains ($result.stderr | str replace --all --regex '[\s│|]+' ' ') $message
}

def write-lock [file: path, entries] {
    {version: 1, extensions: $entries} | to json | save --force $file
}

def main [] {
    let state = mktemp --directory
    let dupin = stub $state
    let lock = $state | path join lock.json
    let publisher = {repository: 1, owner: 2}
    let pinned = {
        name: "word-count"
        source: "github:someone/word-count"
        commit: $COMMIT
        content_hash: $HASH
        github: $publisher
    }
    let spec = $"github:someone/word-count@($COMMIT)"
    let install = $"ext install ($spec) --expect-name word-count --expect-content-hash ($HASH) --json"

    replies $state [
        ((package
            word-count
            github:someone/word-count
            {github: $publisher}
        ))
        (package loose /Users/someone/loose {commit: null})
        (package local file:///tmp/local.git)
        (package token https://secret@example.com/token.git)
        (package "-dashed" github:someone/dashed)
    ]
    let exported = invoke export $lock --dupin $dupin
    assert equal $exported.exit_code 0 $exported.stderr
    assert equal (open $lock) {version: 1, extensions: [$pinned]}
    assert not ((open --raw $lock) =~ "granted|secret|Users")
    assert str contains $exported.stdout $"Locked 1 extension in ($lock)."
    assert str contains $exported.stdout "Left out token: a lock holds only"
    assert str contains $exported.stdout "Left out -dashed: a lock holds only"
    refused "already exists" export $lock --dupin $dupin

    let link = $state | path join link.json
    let target = $state | path join target.json
    ^ln -s $target $link
    refused "already exists" export $link --dupin $dupin
    assert not ($target | path exists)

    replies $state [
        (package weather github:someone/Forecast)
        (package forecast github:someone/forecast.git)
    ]
    (refused
        "forecast and weather are installed from the same source"
        export
        ($state | path join twice.json)
        --dupin
        $dupin
    )
    assert not ($state | path join twice.json | path exists)

    replies $state [] {
        $spec: ($pinned | merge {changed: true})
    }
    let preview = invoke restore $lock --dupin $dupin
    assert equal $preview.exit_code 0 $preview.stderr
    assert str contains $preview.stdout "fetch and install 1 package."
    assert equal (calls $state) ["ext list --json"]

    rm ($state | path join calls)
    let applied = invoke restore $lock --apply --dupin $dupin
    assert equal $applied.exit_code 0 $applied.stderr
    assert equal (calls $state) ["ext list --json" $install]

    replies $state [
        ((package
            word-count
            github:someone/word-count
            {github: $publisher}
        ))
    ]
    assert equal (invoke restore $lock --apply --dupin $dupin).exit_code 0
    assert equal (calls $state) ["ext list --json"]

    for other in [
        (package word-count github:other/word-count)
        (
            package word-count github:someone/word-count {
                github: {repository: 9, owner: 2}
            }
        )
        (package word-count github:someone/word-count)
        (
            package word-count github:someone/word-count {
                content_hash: ($HASH | str replace "0" "f")
            }
        )
        (
            package word-count github:someone/word-count {
                commit: ($COMMIT | str replace "0" "f")
            }
        )
        (package renamed github:Someone/Word-Count)
        (package word-count github:someone/word-count {state: "modified"})
    ] {
        replies $state [$other]
        assert not equal (invoke restore $lock --apply --dupin $dupin).exit_code 0
        assert equal (calls $state) ["ext list --json"]
    }

    replies $state [] {
        $spec: {error: "hash-mismatch"}
    }
    assert not equal (invoke restore $lock --apply --dupin $dupin).exit_code 0
    assert equal (calls $state) ["ext list --json" $install]

    replies $state [] {
        $spec: ($pinned | merge {github: {repository: 1, owner: 9}})
    }
    (refused
        "another GitHub repository or owner than the lock records, so it was removed again"
        restore
        $lock
        --apply
        --dupin
        $dupin
    )
    assert equal (calls $state) ["ext list --json" $install "ext remove word-count --json"]

    let other = $pinned | merge {name: "other", source: "github:someone/other", github: null}
    let other_spec = $"github:someone/other@($COMMIT)"
    write-lock $lock [$pinned $other]
    replies $state [] {
        $spec: {error: "hash-mismatch"}
        $other_spec: ($other | merge {changed: true})
    }
    refused "word-count: `" restore $lock --apply --dupin $dupin
    assert equal (calls $state) [
        "ext list --json"
        $install
        $"ext install ($other_spec) --expect-name other --expect-content-hash ($HASH) --json"
    ]
    assert str contains (invoke restore $lock --apply --dupin $dupin).stdout "Installed other."

    let long = "" | fill --character a --width 101
    for bad in [
        {source: "--upload-pack=touch"}
        {source: "/tmp/folder"}
        {source: "https://token@example.com/x.git"}
        {source: "https://-host/x.git"}
        {source: "ssh://-user@example.com/x.git"}
        {source: "ssh://-host/x.git"}
        {source: "ssh://git@-host/x.git"}
        {source: "git@-host:x.git"}
        {source: "github:./word-count"}
        {source: "github:someone/.."}
        {source: "github:someone/.git"}
        {source: $"github:($long)/word-count"}
        {source: $"github:someone/($long)"}
        {commit: "main"}
        {content_hash: "blake3:aa11"}
        {
            content_hash: ($HASH | str substring 0..<-1)
        }
        {content_hash: $"($HASH)0"}
        {name: "../escape"}
        {name: "-dashed"}
        {name: 1}
        {github: "someone"}
        {
            github: {repository: 1}
        }
        {
            github: {repository: "1", owner: 2}
        }
        {source: "https://example.com/x.git"}
    ] {
        write-lock $lock [
            ($pinned | merge $bad)
        ]
        replies $state []
        refused "entries 1 need" restore $lock --apply --dupin $dupin
        assert equal (calls $state) []
    }

    let longest = $long | str substring 1..
    for good in [
        $"github:($longest)/($longest).git"
        "https://example.com:8443/x.git"
        "ssh://git@example.com:22/x.git"
        "git@example.com:team/x.git"
    ] {
        write-lock $lock [
            ($pinned | merge {source: $good, github: null})
        ]
        replies $state []
        let result = invoke restore $lock --dupin $dupin
        assert equal $result.exit_code 0 $result.stderr
    }

    for bad in [
        ["not json {" "isn't valid JSON"]
        ["[]" "isn't a version 1 extension lock"]
        ["{}" "isn't a version 1 extension lock"]
        [
            '{"version": "1", "extensions": []}'
            "isn't a version 1 extension lock"
        ]
        ['{"version": 1}' "needs a list of `extensions`"]
        ['{"version": 1, "extensions": {}}' "needs a list of `extensions`"]
        [
            '{"version": 1, "extensions": "word-count"}'
            "needs a list of `extensions`"
        ]
        ['{"version": 1, "extensions": [1, null]}' "entries 1, 2 need"]
        [
            '{"version": 1, "extensions": [{"name": "word-count"}]}'
            "entries 1 need"
        ]
    ] {
        $bad.0 | save --force $lock
        replies $state []
        refused $bad.1 restore $lock --apply --dupin $dupin
        assert equal (calls $state) []
    }

    for entries in [
        []
        [
            ($pinned | merge {status: "present"})
        ]
    ] {
        write-lock $lock $entries
        replies $state [] {
            $spec: ($pinned | merge {changed: true})
        }
        let result = invoke restore $lock --apply --dupin $dupin
        assert equal $result.exit_code 0 $result.stderr
        assert equal (calls $state) (["ext list --json"] ++ ($entries | each { $install }))
    }
    rm --recursive --force $state
}
