#!/usr/bin/env nix
#! nix shell --inputs-from .. nixpkgs#nushell --command nu --no-config-file

use commit-title.nu [problem]

const TEMPLATE = path self ../.github/PULL_REQUEST_TEMPLATE.md
const OPTIONAL_SECTIONS = ['Screenshots or recording']

def main []: nothing -> nothing {
    help main
}

# Print the pull request title with what a rewrite can settle fixed, or the title as it is.
def "main fix-title" [title: string]: nothing -> string {
    fix-title $title
}

# Check a pull request body against the pull request template.
def "main check-body" [body: string]: nothing -> nothing {
    let problems = body-problems $body (open --raw $TEMPLATE)
    if ($problems | is-not-empty) {
        error make --unspanned {
            msg: $"The pull request body does not follow .github/PULL_REQUEST_TEMPLATE.md:\n($problems | each {|problem| $'- ($problem)' } | str join "\n")"
        }
    }
}

export def fix-title [title: string]: nothing -> string {
    let words = $title | str trim | str replace --all --regex '\s+' ' '
    let parts = $words
    | parse --regex '^(?<type>[A-Za-z]+)(?:\((?<scope>[^)]*)\))?(?<breaking>!?) ?: ?(?<description>.*)$'
    if ($parts | is-empty) {
        return $title
    }
    let parts = $parts | first
    let scope = if $parts.scope == '' or $parts.scope == null {
        ''
    } else {
        let name = $parts.scope | str trim | str lowercase | str replace --all --regex '[ _]+' '-'
        $"\(($name)\)"
    }
    let description = $parts.description | str trim | str trim --right --char '.'
    let fixed = $"($parts.type | str lowercase)($scope)($parts.breaking): ($description)"
    if (problem $fixed) == null { $fixed } else { $title }
}

export def body-problems [body: string, template: string]: nothing -> list<string> {
    let written = $body | sections
    let expected = $template | sections
    $expected
    | columns
    | where {|heading| $heading not-in $OPTIONAL_SECTIONS }
    | each {|heading|
        if $heading not-in ($written | columns) {
            $'"## ($heading)" is missing'
        } else if ($written | get $heading) == '' {
            $'"## ($heading)" is empty'
        } else if ($written | get $heading) == ($expected | get $heading) {
            $'"## ($heading)" still has the template text'
        }
    }
    | compact
}

def sections []: string -> record {
    lines
    | reduce --fold {heading: null, found: {}} {|line, state|
        if ($line | str starts-with '## ') {
            let heading = $line | str substring 3.. | str trim
            {heading: $heading, found: ($state.found | upsert $heading [])}
        } else if $state.heading == null {
            $state
        } else {
            {
                heading: $state.heading
                found: ($state.found | update $state.heading {|found| $found | get $state.heading | append $line })
            }
        }
    }
    | get found
    | items {|heading, text|
        [$heading, ($text | str join "\n" | str replace --all --regex '(?s)<!--.*?-->' '' | str trim)]
    }
    | into record
}
