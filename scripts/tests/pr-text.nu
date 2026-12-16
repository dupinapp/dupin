use std/assert
use ../pr-text.nu [fix-title body-problems]

const TEMPLATE = "## What changed?

Describe the change.

## Why?

Explain.

## Verification

List the checks.

## Screenshots or recording

For app changes.
"

def main [] {
    assert equal (fix-title 'feat(search): keep the panel empty') 'feat(search): keep the panel empty'
    assert equal (fix-title 'Feat(Search): keep the panel empty.') 'feat(search): keep the panel empty'
    assert equal (fix-title 'fix:missing space') 'fix: missing space'
    assert equal (fix-title 'fix :  extra   space') 'fix: extra space'
    assert equal (fix-title 'fix(e2e_tests)!: drop the recorder') 'fix(e2e-tests)!: drop the recorder'
    assert equal (fix-title '  docs: trim me  ') 'docs: trim me'
    assert equal (fix-title 'Add `pullfrog.yml` workflow') 'Add `pullfrog.yml` workflow'
    assert equal (fix-title 'feature(search): unknown type') 'feature(search): unknown type'
    assert equal (fix-title 'feat(search, panel): two scopes') 'feat(search, panel): two scopes'

    let complete = "## What changed?\n\nA.\n\n## Why?\n\nB.\n\n## Verification\n\nC.\n"
    assert equal (body-problems $complete $TEMPLATE) []
    assert equal (
        body-problems ($complete + "\n## Screenshots or recording\n\nvideo\n") $TEMPLATE
    ) []
    assert equal (body-problems $TEMPLATE $TEMPLATE) [
        '"## What changed?" still has the template text'
        '"## Why?" still has the template text'
        '"## Verification" still has the template text'
    ]
    assert equal (
        body-problems "## What changed?\n\nA.\n\n## Why?\n\n<!-- later -->\n" $TEMPLATE
    ) [
        '"## Why?" is empty'
        '"## Verification" is missing'
    ]
    assert equal (body-problems '' $TEMPLATE) [
        '"## What changed?" is missing'
        '"## Why?" is missing'
        '"## Verification" is missing'
    ]
}
