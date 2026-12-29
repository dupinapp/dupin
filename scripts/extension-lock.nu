#!/usr/bin/env nix
#! nix shell --inputs-from .. nixpkgs#nushell --command nu --no-config-file

use dupin-cli.nu dupin-json

const FORMAT = 1

const URL_SOURCES = [
    '^https://[^-/@\s\p{C}?#][^/@\s\p{C}?#]*/[^\s\p{C}?#]+$'
    '^ssh://([A-Za-z0-9._][A-Za-z0-9._-]*@)?[^-/@:\s\p{C}?#][^/@:\s\p{C}?#]*(:[0-9]+)?/[^\s\p{C}?#]+$'
    '^[A-Za-z0-9._][A-Za-z0-9._-]*@[A-Za-z0-9.][A-Za-z0-9.-]*:[^\s\p{C}?#]+$'
]

def github-name [name: string]: nothing -> bool {
    $name =~ '^[A-Za-z0-9._-]{1,100}$' and $name not-in ["." ".."]
}

def github-source [source: string]: nothing -> bool {
    let parts = $source | str replace "github:" "" | split row "/"
    ($parts | length) == 2 and (github-name $parts.0) and (github-name ($parts.1 | str replace --regex '\.git$' ''))
}

def portable [source]: nothing -> bool {
    if ($source | describe) != "string" {
        false
    } else if ($source | str starts-with "github:") {
        github-source $source
    } else {
        $URL_SOURCES | any {|shape| $source =~ $shape }
    }
}

def matches [value, shape: string]: nothing -> bool {
    ($value | describe) == "string" and $value =~ $shape
}

def is-record [value]: nothing -> bool {
    $value | describe | str starts-with "record"
}

def publisher-shape [entry]: nothing -> bool {
    let publisher = $entry.github?
    $publisher == null or (
        ($entry.source | str starts-with "github:")
        and (is-record $publisher)
        and ($publisher.repository? | describe) == "int"
        and ($publisher.owner? | describe) == "int"
    )
}

def same-publisher [locked, found]: nothing -> bool {
    $locked == null or (
        $found != null and $found.repository == $locked.repository and $found.owner == $locked.owner
    )
}

def locked-fields [package: record]: nothing -> record {
    let pins = $package | select name source commit content_hash
    if $package.github? == null {
        $pins
    } else {
        $pins | insert github $package.github
    }
}

def pinned [entry]: nothing -> bool {
    (
        (is-record $entry)
        and (matches $entry.name? '^[a-z0-9][a-z0-9-]{0,63}$')
        and (portable $entry.source?)
        and (matches $entry.commit? '^([0-9a-f]{40}|[0-9a-f]{64})$')
        and (matches $entry.content_hash? '^blake3:[0-9a-f]{64}$')
        and (publisher-shape $entry)
    )
}

def key [source: string]: nothing -> string {
    if ($source | str starts-with "github:") {
        $source | str lowercase | str replace --regex '\.git$' ''
    } else {
        $source
    }
}

def counted [count: int, noun: string]: nothing -> string {
    if $count == 1 { $"1 ($noun)" } else { $"($count) ($noun)s" }
}

def installed [dupin: string]: nothing -> list<any> {
    (dupin-json $dupin [ext list]).packages
}

def read-lock [file: path]: nothing -> list<any> {
    let text = open --raw $file
    let parsed = try {
        {
            lock: ($text | from json --strict)
        }
    } catch {
        null
    }
    if $parsed == null {
        error make --unspanned {msg: $"($file) isn't valid JSON"}
    }
    let lock = $parsed.lock
    if not (is-record $lock) or $lock.version? != $FORMAT {
        error make --unspanned {msg: $"($file) isn't a version ($FORMAT) extension lock"}
    }
    let entries = $lock.extensions?
    if ($entries | describe) !~ '^(list|table)' {
        error make --unspanned {msg: $"($file) needs a list of `extensions`"}
    }
    let bad = $entries | enumerate | where {|row| not (pinned $row.item) } | get index
    if ($bad | is-not-empty) {
        error make --unspanned {
            msg: $"($file): entries ($bad | each { $in + 1 } | str join ', ') need a name, a remote source without credentials, a full commit and a content hash"
        }
    }
    if ($entries.name | uniq | length) != ($entries | length) or ($entries | each {|entry| key $entry.source } | uniq | length) != ($entries | length) {
        error make --unspanned {msg: $"($file) names a package or a source twice"}
    }
    $entries | each {|entry| locked-fields $entry }
}

def plan [wanted: list<any>, have: list<any>]: nothing -> list<any> {
    $wanted | each {|entry|
        let same_name = $have | where name == $entry.name
        let same_source = $have | where {|other| (key $other.source) == (key $entry.source) }
        let status = if ($same_name | is-not-empty) {
            let found = $same_name | first
            if (key $found.source) != (key $entry.source) or $found.commit? != $entry.commit or $found.content_hash != $entry.content_hash {
                "conflict: installed with another source, commit or content"
            } else if not (same-publisher $entry.github? $found.github?) {
                "conflict: installed from another GitHub repository or owner"
            } else if $found.state != "installed" {
                $"($found.state): run `dupin ext sync`"
            } else {
                "present"
            }
        } else if ($same_source | is-not-empty) {
            $"conflict: its source is installed as ($same_source | first | get name)"
        } else {
            "install"
        }
        $entry | insert status $status
    }
}

def install [dupin: string, entry: record] {
    let source = $"($entry.source)@($entry.commit)"
    let pin = [--expect-name $entry.name --expect-content-hash $entry.content_hash]
    let installed = dupin-json $dupin [ext install $source ...$pin]
    if not (same-publisher $entry.github? $installed.github?) {
        let removal = try {
            dupin-json $dupin [ext remove $entry.name] | ignore
            "so it was removed again"
        } catch {|error|
            $"and removing it failed, so run `dupin ext remove ($entry.name)`. ($error.msg)"
        }
        error make --unspanned {
            msg: $"($entry.source) now has another GitHub repository or owner than the lock records, ($removal)"
        }
    }
}

# Write the installed Git and GitHub extensions' pins to a new lock file.
def "main export" [
    file: path # The lock file to create; an existing file is left alone.
    --dupin: string = "dupin" # The dupin command to run.
] {
    if ($file | path exists --no-symlink) {
        error make --unspanned {msg: $"($file) already exists; choose a new file"}
    }
    let have = installed $dupin | sort-by name
    let entries = $have
    | where {|package| pinned $package }
    | each {|package| locked-fields $package }
    let repeated = $entries | each {|entry| key $entry.source } | uniq --repeated
    if ($repeated | is-not-empty) {
        let names = $entries | where {|entry| (key $entry.source) == ($repeated | first) } | get name
        error make --unspanned {
            msg: $"($names | str join ' and ') are installed from the same source, and a lock holds each source once. Remove all but one with `dupin ext remove`, then export again."
        }
    }
    {version: $FORMAT, extensions: $entries} | to json --indent 2 | $in + "\n" | save $file
    print $"Locked (counted ($entries | length) extension) in ($file)."
    for package in ($have | where {|package| not (pinned $package) }) {
        print $"Left out ($package.name): a lock holds only `github:`, HTTPS and SSH sources, no HTTPS URL with a user name, and no name starting with `-`."
    }
}

# Preview what restoring a lock would install; --apply installs it.
def "main restore" [
    file: path # A lock file from `export`.
    --apply # Fetch and install the missing packages with `dupin ext install`.
    --dupin: string = "dupin" # The dupin command to run.
] {
    let steps = plan (read-lock $file) (installed $dupin)
    for step in $steps {
        print $"($step.name)  ($step.source) @ ($step.commit | str substring 0..<12)  ($step.status)"
    }
    let missing = $steps | where status == "install"
    let conflicts = $steps
    | where status not-in ["install" "present"]
    | each {|step| {name: $step.name, reason: $step.status} }
    let failed = if $apply {
        $missing | each {|entry|
            try {
                install $dupin $entry
                print $"Installed ($entry.name)."
                null
            } catch {|error|
                {name: $entry.name, reason: $error.msg}
            }
        }
    } else {
        []
    }
    if $apply and ($failed | length) < ($missing | length) {
        print "Nothing was granted or turned on; review each extension in Settings → Extensions."
    } else if not $apply and ($missing | is-not-empty) {
        print $"Preview only. Run again with --apply to fetch and install (counted ($missing | length) package)."
    }
    let unrestored = $conflicts ++ $failed
    if ($unrestored | is-not-empty) {
        let reasons = $unrestored | each {|package| $"($package.name): ($package.reason)" } | str join (char newline)
        error make --unspanned {msg: $"Not restored, and nothing replaced them:\n($reasons)"}
    }
}

def main [] {
    help main
}
