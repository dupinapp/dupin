export def traced [
    out: path
    cli: record
    package: string
    capability: string
    stage: closure
] {
    let transcript = $out | path join permission-trace.txt
    let binary = $cli.binary
    let run = {|words: list<string>|
        let reply = with-env {XDG_RUNTIME_DIR: $cli.runtime} { ^$binary ext trace ...$words | complete }
        let said = $"($reply.stdout)($reply.stderr)" | str trim
        $"$ dupin ext trace ($words | str join ' ')(char newline)($said)(char newline)[exit ($reply.exit_code)](char newline)" | save --append $transcript
        $reply
    }
    let trace = {|words: list<string>|
        let reply = do $run $words
        if $reply.exit_code != 0 {
            error make {msg: $"dupin ext trace failed; see ($transcript)"}
        }
        $reply.stdout | from json
    }
    do $trace [start $package] | ignore
    let unknown = do $run [start calendar]
    if $unknown.exit_code != 1 or not ($unknown.stderr | str contains 'bundled:calendar') {
        error make {msg: $"An unknown name wasn't refused; see ($transcript)"}
    }
    do $stage
    let shown = do $trace [show]
    let fields = $shown.events | each {|event| $event | columns | sort } | uniq
    let decisions = $shown.events | where capability == $capability | get decision | uniq
    let shape = [
        [capability decision unix_ms]
    ]
    if $shown.package != $package or $fields != $shape or $decisions != [needs_consent allowed] {
        error make {msg: $"Unexpected permission trace; see ($transcript)"}
    }
    do $trace [stop] | ignore
    let stopped = do $trace [show]
    if $stopped.active or ($stopped.events | is-not-empty) {
        error make {msg: $"The permission trace outlived stop; see ($transcript)"}
    }
}
