export def dupin-json [dupin: string, args: list<string>]: nothing -> any {
    let done = ^$dupin ...$args --json | complete
    let reply = try {
        $done.stdout | from json
    } catch {
        null
    }
    if $done.exit_code != 0 {
        let why = $reply.error? | default ($done.stderr | str trim)
        error make --unspanned {msg: $"`($dupin) ($args | first 2 | str join ' ')` failed: ($why)"}
    }
    $reply
}
