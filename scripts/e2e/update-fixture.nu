export def prepare-update-app [source: path, out: path]: nothing -> string {
    let source = $source | path expand
    let app = $out | path expand | path join Dupin.app
    if ($app | path exists) {
        ^chmod -R u+w $app
        rm --recursive --force $app
    }
    ^ditto $source $app
    let plist = $app | path join Contents Info.plist
    ^chmod u+w $plist
    let feed = (^plutil -extract DupinUpdateFeed raw -o - $plist | complete)
    if $feed.exit_code != 0 {
        ^plutil -insert DupinUpdateFeed -string 'https://example.invalid/update.json' $plist
    }
    $app
}
