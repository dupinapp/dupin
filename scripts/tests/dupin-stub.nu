export def stub [state: path]: nothing -> string {
    let program = $state | path join dupin
    [
        $"#!($nu.current-exe) --no-config-file"
        $"const STATE = '($state)'"
        'def --wrapped main [...args: string] {'
        '    $"($args | str join " ")\n" | save --append ($STATE | path join calls)'
        '    let replies = open ($STATE | path join replies.json)'
        '    let command = $args | first 2 | str join " "'
        '    if $command == "config set" {'
        '        cp ($args | get 2) ($STATE | path join base.json)'
        '        cp ($args | get 3) ($STATE | path join desired.json)'
        '        print "null"'
        '    } else if $command == "ext install" {'
        '        let reply = $replies.install | get ([($args | get 2)] | into cell-path)'
        '        print ($reply | to json)'
        '        if $reply.error? != null { exit 1 }'
        '    } else {'
        '        print ($replies | get ([$command] | into cell-path) | to json)'
        '    }'
        '}'
    ] | str join "\n" | save --force $program
    ^chmod +x $program
    $program
}

export def calls [state: path]: nothing -> list<string> {
    let log = $state | path join calls
    if ($log | path exists) {
        open --raw $log | lines
    } else {
        []
    }
}
