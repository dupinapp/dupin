#!/usr/bin/env nix
#! nix shell --inputs-from ../.. nixpkgs#nushell --command nu --no-config-file

use std/assert
use dupin-stub.nu [calls stub]

const SCRIPT = path self ../launcher-import.nu
const WEB_DEFAULTS = path self ../../extensions/web-search/main.ts

def --wrapped invoke [...args: string]: nothing -> record {
    ^$nu.current-exe --no-config-file $SCRIPT ...$args | complete
}

def replies [state: path, config: record] {
    {
        "config get": $config
        "ext list": {
            packages: [
                {keyword: "wc"}
            ]
        }
    } | to json | save --force ($state | path join replies.json)
    rm --force ($state | path join calls) ($state | path join desired.json)
}

def writes [state: path]: nothing -> list<string> {
    calls $state | where $it starts-with "config set"
}

def main [] {
    let state = mktemp --directory
    let dupin = stub $state
    let existing = {
        snippets: {
            old: {text: "keep me"}
        }
        web_searches: {
            g: {name: "Google", url: "https://www.google.com/search?q={query}"}
        }
        hotkey: "alt+space"
    }

    let collection = $state | path join collection
    mkdir $collection
    for snippet in [
        {
            uid: "1"
            name: "Signature"
            keyword: "sig"
            snippet: "Best wishes {date}"
        }
        {
            uid: "2"
            name: "Code"
            keyword: "code"
            snippet: "fn f() { return {a: 1}; }"
        }
        {
            uid: "3"
            name: "Cursor"
            keyword: "cur"
            snippet: "a {cursor} b"
        }
        {
            uid: "4"
            name: "Clash"
            keyword: "old"
            snippet: "replace me"
        }
        {
            uid: "5"
            name: "Bare"
            keyword: ""
            snippet: "no keyword"
        }
    ] {
        {alfredsnippet: $snippet} | to json | save ($collection | path join $"($snippet.name) [($snippet.uid)].json")
    }
    let archive = $state | path join test.alfredsnippets
    do {
        cd $collection
        ^zip -q $archive ...(ls | get name)
    }

    replies $state $existing
    let preview = invoke $archive --dupin $dupin
    assert equal $preview.exit_code 0 $preview.stderr
    assert str contains $preview.stdout "Preview only"
    assert not ($preview.stdout =~ "Best wishes|replace me")
    assert equal (writes $state) []

    let applied = invoke $archive --apply --dupin $dupin
    assert equal $applied.exit_code 0 $applied.stderr
    let desired = open ($state | path join desired.json)
    assert equal ($desired.snippets | columns | sort) [code old sig]
    assert equal $desired.snippets.old {text: "keep me"}
    assert equal $desired.snippets.sig {name: "Signature", text: "Best wishes {date}"}
    assert equal ($desired | reject snippets) ($existing | reject snippets)
    assert equal (open ($state | path join base.json)) $existing

    replies $state $desired
    let again = invoke $archive --apply --dupin $dupin
    assert str contains $again.stdout "Nothing to add."
    assert equal (writes $state) []

    let quicklinks = $state | path join quicklinks.json
    [
        {name: "Docs", link: "https://docs.example/?q={Query}"}
        {name: "Taken", link: "https://taken.example/?q={argument}"}
        {name: "Extension", link: "https://extension.example/?q={query}"}
        {name: "Changed", link: "https://changed.example/?q={query}"}
        {name: "Secret", link: "https://example.com/?api_key=abc&q={query}"}
        {name: "File", link: "file:///tmp/{query}"}
        {name: "Two", link: "https://example.com/?q={argument}&r={argument}"}
        {name: "Unnamed", link: "https://unnamed.example/?q={query}"}
    ] | to json | save $quicklinks
    let keywords = $state | path join keywords.json
    {
        Docs: "docs"
        Taken: "in"
        Extension: "wc"
        Changed: "g"
        Secret: "s"
        File: "f"
        Two: "t"
    } | to json | save $keywords
    replies $state $existing
    let imported = invoke $quicklinks --keywords $keywords --apply --dupin $dupin
    assert equal $imported.exit_code 0 $imported.stderr
    assert not ($imported.stdout =~ "api_key")
    let searches = (open ($state | path join desired.json)).web_searches
    assert equal ($searches | columns | sort) [docs g]
    assert equal $searches.docs {name: "Docs", url: "https://docs.example/?q={query}"}
    assert equal $searches.g $existing.web_searches.g

    let links = $state | path join searches.txt
    "alfred://customsearch/Search%20Github%20for%20%27%7Bquery%7D%27/ghs/utf8/nospace/https%3A%2F%2Fgithub.com%2Fsearch%3Fq%3D%7Bquery%7D\nalfred://customsearch/Partly/pp/utf8/nospace/https://example.com/search?q=%7Bquery%7D\n" | save $links
    replies $state $existing
    assert equal (invoke $links --apply --dupin $dupin).exit_code 0
    let searches = (open ($state | path join desired.json)).web_searches
    assert equal $searches.ghs {name: "Github", url: "https://github.com/search?q={query}"}
    assert equal $searches.pp {name: "Partly", url: "https://example.com/search?q={query}"}

    replies $state {
        snippets: {}
    }
    assert equal (invoke $links --apply --dupin $dupin).exit_code 0
    let searches = (open ($state | path join desired.json)).web_searches
    assert equal ($searches | columns | sort) [
        g
        gh
        ghs
        maps
        pp
        yt
    ]
    let defaults = open --raw $WEB_DEFAULTS
    for keyword in [g gh maps yt] {
        assert str contains $defaults ($searches | get $keyword | get url)
    }
    assert equal (open ($state | path join base.json)) {snippets: {}}

    let unknown = $state | path join unknown.json
    "{\"rayconfig\": true}" | save $unknown
    assert not equal (invoke $unknown --apply --dupin $dupin).exit_code 0
    rm --recursive --force $state
}
