#!/usr/bin/env nix
#! nix shell --inputs-from .. nixpkgs#nushell --command nu --no-config-file

use dupin-cli.nu dupin-json

const DEFAULT_SEARCHES = {
    g: {name: "Google", url: "https://www.google.com/search?q={query}"}
    gh: {name: "GitHub", url: "https://github.com/search?q={query}"}
    maps: {name: "Apple Maps", url: "maps://?q={query}"}
    yt: {
        name: "YouTube"
        url: "https://www.youtube.com/results?search_query={query}"
    }
}

const RESERVED = [
    in
    cal
    clip
    snap
    web
    help
    emoji
    quit
    contact
]

const UNSUPPORTED = '\{(cursor|argument|snippet|uuid|random|calculator|browser-tab|selection|isodate|day|var|const|query)([ :|+\-][^{}]*)?\}|\{(clipboard|date|time|datetime)[ :|+\-][^{}]*\}'
const SECRET_PARAMETER = '(?i)[?&#;]([a-z0-9]+[_-])*(api[_-]?key|key|token|auth|authorization|jwt|secret|password|passwd|session(id)?|sig|signature)='
const ENTRY_LIMIT = 4096
const FILE_LIMIT = 1048576
const CONFIG_LIMIT = 65536

def fail [message: string] {
    error make --unspanned {msg: $message}
}

def text [value]: nothing -> string {
    if ($value | describe) == "string" { $value } else { "" }
}

def bytes [value: string]: nothing -> int {
    $value | into binary | bytes length
}

def printable [value: string]: nothing -> string {
    $value | str replace --all --regex '[\p{Cc}\p{Cf}]' ' '
}

def item [
    kind: string
    keyword: string
    name: string
    value: string
    note: string = ""
]: nothing -> record {
    {
        kind: $kind
        keyword: $keyword
        name: $name
        value: $value
        note: $note
    }
}

def alfred-search [line: string]: nothing -> record {
    let parts = $line | str replace "alfred://customsearch/" "" | split row "/"
    if ($parts | length) < 5 or ($parts | get 2) != "utf8" {
        return ((item
            search
            ""
            "unreadable link"
            ""
            "not a UTF-8 Alfred web search link"
        ))
    }
    let rest = $parts | skip 4 | str join "/"
    let url = if $rest =~ '^[a-zA-Z]+://' {
        $rest | str replace --all --regex '(?i)%7Bquery%7D' '{query}'
    } else {
        $rest | url decode | str replace --all ' ' '%20'
    }
    let name = $parts
    | first
    | url decode
    | str replace --regex '(?i)\s*(\bfor\s+)?[''"‘“]?\{query\}[''"’”]?' ''
    | str replace --regex '^Search\s+' ''
    | str trim
    item search ($parts | get 1) $name $url
}

def raycast [entry, keywords: record]: nothing -> record {
    if not ($entry | describe | str starts-with "record") {
        return (item unknown "" "entry" "" "not an object")
    }
    let name = text $entry.name?
    let chosen = $keywords | get --optional ([$name] | into cell-path) | default (text $entry.keyword?)
    if ($entry.link? | describe) == "string" {
        let url = $entry.link | str replace --all --regex '\{(Query|argument)\}' '{query}'
        let note = if (text $entry.openWith?) != "" { "opens in the default app, not the one Raycast used" } else { "" }
        item search $chosen $name $url $note
    } else if ($entry.text? | describe) == "string" {
        item snippet $chosen $name $entry.text
    } else {
        item unknown "" $name "" "neither a snippet nor a quicklink"
    }
}

def alfred-snippets [file: path, keywords: record]: nothing -> list<any> {
    let scratch = mktemp --directory
    try {
        let archive = $scratch | path join export.zip
        let unpacked = $scratch | path join unpacked
        cp $file $archive
        mkdir $unpacked
        let listing = ^unzip -Z -1 $archive | complete
        let details = ^unzip -Z $archive | complete
        if $listing.exit_code != 0 or $details.exit_code != 0 {
            fail $"($file) isn't a readable archive"
        }
        if ($details.stdout | lines | any {|line| $line starts-with "l" }) {
            fail $"($file) holds a symbolic link"
        }
        if ($listing.stdout | lines | length) > $ENTRY_LIMIT {
            fail $"($file) holds more than ($ENTRY_LIMIT) files"
        }
        let blocks = $FILE_LIMIT / 1024 | into int
        let extracted = ^/bin/bash -c 'ulimit -f "$1" && exec unzip -qq -n "$2" "*.json" -d "$3"' bash $blocks $archive $unpacked | complete
        if $extracted.exit_code != 0 {
            fail $"($file) has no snippets that can be unpacked, or one over ($FILE_LIMIT) bytes"
        }
        let items = glob ($unpacked | path join '**/*.json') --no-dir
        | sort
        | each {|path|
                let snippet = try { (open --raw $path | from json).alfredsnippet } catch { null }
                if not ($snippet | describe | str starts-with "record") {
                    item unknown "" ($path | path basename) "" "not an Alfred snippet"
                } else {
                    let name = text $snippet.name?
                    let chosen = $keywords | get --optional ([$name] | into cell-path) | default (text $snippet.keyword?)
                    item snippet $chosen $name (text $snippet.snippet?)
                }
            }
        rm --recursive --force $scratch
        $items
    } catch {|error|
        rm --recursive --force $scratch
        fail $error.msg
    }
}

def parse [file: path, keywords: record]: nothing -> list<any> {
    if ($file | str ends-with ".alfredsnippets") {
        return (alfred-snippets $file $keywords)
    }
    let raw = open --raw $file | decode utf-8
    let links = $raw | lines | str trim | where $it != ""
    if ($links | is-not-empty) and ($links | all {|line| $line starts-with "alfred://customsearch/" }) {
        return ($links | each {|line| alfred-search $line })
    }
    let entries = try {
        $raw | from json
    } catch {
        null
    }
    if $entries == null or not ($entries | describe | str replace --regex '<.*' '' | $in in [list table]) {
        fail $"($file) isn't a supported export: a .alfredsnippets collection, Alfred web search links, or a Raycast snippets or quicklinks JSON file"
    }
    $entries | each {|entry| raycast $entry $keywords }
}

def template-problem [url: string]: nothing -> string {
    if $url == "maps://?q={query}" {
        return ""
    }
    if not ($url =~ '(?i)^https?://[^/?#:\s]+(:\d+)?([/?#]\S*)?$') or $url =~ '\p{Cc}' {
        "only http and https URLs can be web searches"
    } else if ($url | split row "{query}" | length) != 2 {
        "needs exactly one {query}"
    } else if ($url | str replace "{query}" "") =~ '\{[A-Za-z][^{}]*\}' {
        "uses a placeholder Dupin doesn't have"
    } else if ($url =~ '(?i)^https?://[^/?#]*(@|\{query\})') or ($url =~ $SECRET_PARAMETER) {
        "may carry a credential, or puts the query in the host"
    } else if (bytes $url) > 4096 {
        "the URL is too long"
    } else {
        ""
    }
}

def name-problem [name: string]: nothing -> string {
    if $name == "" {
        ""
    } else if ($name | str trim) == "" or $name =~ '\p{Cc}' {
        "its name is blank or holds a control character"
    } else if ($name | split chars --code-points | length) > 80 {
        "its name is over 80 characters"
    } else {
        ""
    }
}

def problem [entry: record]: nothing -> string {
    let named = name-problem $entry.name
    if $entry.kind == "unknown" {
        $entry.note
    } else if $named != "" {
        $named
    } else if $entry.kind == "search" {
        if $entry.keyword == "" {
            "has no keyword; give one with --keywords"
        } else if not ($entry.keyword =~ '^[A-Za-z0-9_-]{1,32}$') {
            "its keyword must be up to 32 ASCII letters, digits, _ or -"
        } else if ($entry.name | str contains "{query}") {
            "its name holds {query}"
        } else {
            template-problem $entry.value
        }
    } else if $entry.keyword == "" {
        "has no keyword; give one with --keywords"
    } else if $entry.keyword =~ '[\s\p{Cc}]' or (bytes $entry.keyword) > 32 {
        "its keyword must be up to 32 bytes without spaces"
    } else if $entry.value == "" or (bytes $entry.value) > 65536 {
        "its text is empty or over 64 KiB"
    } else if $entry.value =~ $UNSUPPORTED {
        "uses a placeholder Dupin doesn't have"
    } else {
        ""
    }
}

def stored [entry: record]: nothing -> record {
    if $entry.kind == "search" {
        {
            name: (if $entry.name == "" { $entry.keyword } else { $entry.name })
            url: $entry.value
        }
    } else if $entry.name == "" {
        {text: $entry.value}
    } else {
        {name: $entry.name, text: $entry.value}
    }
}

def plan [entries: list<any>, config: record, taken: list<string>]: nothing -> list<any> {
    let searches = $config.web_searches? | default $DEFAULT_SEARCHES
    let snippets = $config.snippets? | default {}
    $entries | reduce --fold [] {|entry, done|
        let existing = if $entry.kind == "search" { $searches } else { $snippets }
        let found = $existing | get --optional ([$entry.keyword] | into cell-path)
        let why = problem $entry
        let status = if $why != "" {
            $"skip: ($why)"
        } else if ($done | any {|other| $other.kind == $entry.kind and $other.keyword == $entry.keyword and $other.status == "add" }) {
            "skip: the export uses this keyword twice"
        } else if $found != null {
            if $found == (stored $entry) { "unchanged" } else { "conflict: the keyword is already set; left as it is" }
        } else if $entry.kind == "search" and $entry.keyword in $taken {
            "conflict: something else answers this keyword"
        } else {
            "add"
        }
        $done | append ($entry | insert status $status)
    }
}

def taken-keywords [dupin: string, config: record]: nothing -> list<string> {
    let extensions = (dupin-json $dupin [ext list]).packages | get keyword | compact
    [
        ...$RESERVED
        ...($config.dictionary_keywords? | default [])
        ...($config.snippet_keywords? | default [])
        ...($config.aliases? | default {} | columns)
        ...$extensions
    ]
}

def merged [config: record, key: string, additions: list<any>]: nothing -> record {
    let table = $additions | reduce --fold ($config | get --optional ([$key] | into cell-path) | default {}) {|entry, table|
        $table | insert ([$entry.keyword] | into cell-path) (stored $entry)
    }
    $config | upsert $key $table
}

def save-config [dupin: string, base: record, desired: record] {
    let files = [$base $desired] | each { to json --raw }
    if ($files | any {|file| (bytes $file) > $CONFIG_LIMIT }) {
        fail "the configuration would be larger than `dupin config set` accepts; import fewer entries"
    }
    let scratch = mktemp --directory
    try {
        $files.0 | save ($scratch | path join base.json)
        $files.1 | save ($scratch | path join desired.json)
        dupin-json $dupin [
            config
            set
            ($scratch | path join base.json)
            ($scratch | path join desired.json)
        ] | ignore
        rm --recursive --force $scratch
    } catch {|error|
        rm --recursive --force $scratch
        fail $error.msg
    }
}

# Preview the web searches and snippets in an Alfred or Raycast export; --apply adds the new ones.
def main [
    file: path # A .alfredsnippets collection, a file of Alfred web search links, or a Raycast JSON export.
    --keywords: path # A JSON object from an entry's name to the keyword to give it.
    --apply # Add the new entries with `dupin config set`; existing keywords are never replaced.
    --dupin: string = "dupin" # The dupin command to run.
] {
    let chosen = if $keywords == null {
        {}
    } else {
        try {
            open --raw $keywords | from json
        } catch {
            null
        }
    }
    if not ($chosen | describe | str starts-with "record") or ($chosen | values | any {|value| ($value | describe) != "string" }) {
        fail "--keywords needs a JSON object from names to keywords"
    }
    let entries = parse $file $chosen
    let config = dupin-json $dupin [config get]
    let taken = if ($entries | any {|entry| $entry.kind == "search" }) { taken-keywords $dupin $config } else { [] }
    let steps = plan $entries $config $taken
    for step in $steps {
        let detail = if $step.status != "add" {
            ""
        } else if $step.kind == "search" {
            $"  ($step.value)"
        } else {
            $"  \(($step.value | str length --grapheme-clusters) characters)"
        }
        let note = if $step.note == "" or $step.status != "add" { "" } else { $"  [($step.note)]" }
        print (
            printable $"($step.kind) ($step.keyword) ($step.name)($detail)  ($step.status)($note)"
        )
    }
    let additions = $steps | where status == "add"
    if ($additions | is-empty) {
        print "Nothing to add."
        return
    }
    let searches = $additions | where kind == "search"
    let snippets = $additions | where kind == "snippet"
    if ($snippets | is-not-empty) {
        print "Snippets are written to config.jsonc as plain text. One stored in Dupin under the same keyword, which this can't see, would be hidden by the imported one."
    }
    if not $apply {
        print $"Preview only. Run again with --apply to add ($additions | length) entries."
        return
    }
    let desired = [[key, additions]; [web_searches, $searches] [snippets, $snippets]]
    | where {|group| $group.additions | is-not-empty }
    | reduce --fold $config {|group, desired|
        let desired = if $group.key == "web_searches" and $desired.web_searches? == null {
            $desired | upsert web_searches $DEFAULT_SEARCHES
        } else {
            $desired
        }
        merged $desired $group.key $group.additions
    }
    save-config $dupin $config $desired
    print $"Added ($additions | length) entries."
}
