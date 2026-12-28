# Identifiers

Makes UUIDs and ULIDs on your Mac.

| Keyword   | `uuid`                                            |
| --------- | ------------------------------------------------- |
| Installed | No: an example; copy it to your extensions folder |

Type the keyword and <kbd>↩</kbd> copies a new version 4 UUID. Type `ulid` for a ULID, and add a number for up to 20 of each kind the query matches, as in `ulid 5`; `u 20` matches both, so it makes up to 20 of each.
<kbd>⌘↩</kbd> copies a UUID in uppercase or a ULID in lowercase.

## Limits

- **Don't use these as passwords, tokens, keys or anything else that must be hard to guess.** The random bits come from `Math.random`, and are predictable.
  - The extension engine, QuickJS-ng (through `rquickjs` 0.14), implements it with xorshift64\*, which is not a cryptographic generator.
  - Its only seed is the time the engine was created, in microseconds. A ULID also shows when it was made, which helps anyone guessing that time.
  - All values in one answer come from one sequence, so seeing one may reveal the others.
  - Dupin's SDK gives extensions no `crypto.getRandomValues`, other entropy call or UUID service. This example asks for no permission to run `uuidgen`.
- Uniqueness isn't guaranteed or tested beyond what the fixtures show.
- ULIDs take their time from this Mac's clock and are not monotonic: those made in the same millisecond sort in no particular order.
- Values are made afresh each time the query changes, and aren't stored, so copy the one you want.

## Test it

```sh
dupin ext test examples/extensions/identifiers
```

The fixture fixes the clock and the random seed, so its values are the same on every run.
