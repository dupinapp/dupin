# Unicode

Shows each code point of some text, including the characters you can't see.

| Keyword   | `unicode`                                         |
| --------- | ------------------------------------------------- |
| Installed | No: an example; copy it to your extensions folder |

Type or paste text after the keyword, or look code points up as `U+200B U+FEFF`.
The first row counts them; each row after it gives the code point, general category, UTF-8 bytes and UTF-16 units.
<kbd>↩</kbd> copies the code point, <kbd>⌘↩</kbd> the character, and <kbd>⌘K</kbd> also offers its escape.

## Inspect text from another row

The package also offers **Inspect Code Points** on the text rows of an extension you name, through a [handoff](../../../docs/features/advanced.md#passing-a-result-to-another-extension). It is off until you add it to `config.jsonc`. This offers it on rows from Emoji & Symbols:

```jsonc
{
	"advanced": {
		"kinds": {
			"text": {
				"actions": [
					{
						"title": "Inspect Code Points",
						"from_extension": "bundled:emoji",
						"extension": "unicode/inspect",
					},
				],
			},
		},
	},
}
```

Choose it from the row's actions (<kbd>⌘K</kbd>), allow the package to read the text of text rows (`rows:text`) and confirm sending the text.
It opens `unicode` with that text as the query, and passes it to no other package or host service.
It refuses, with a message, text with line breaks or control characters (tabs included) or longer than 1,024 bytes of UTF-8.
Only rows from the extension you name offer it. Text made only of `U+…` code points is read as a lookup.

## Limits

- Rows are code points, not grapheme clusters, so a joined emoji is several rows.
- Only common invisible characters have names; there is no Unicode name database.
- **Invisible** means a control, format, separator or default-ignorable code point other than the plain space. Other blank glyphs, such as U+2800, aren't flagged, and neither are look-alike letters. It is not a check that text is safe.
- Categories follow the Unicode version in Dupin's JavaScript engine.
- At most 49 code points are listed, and the copy action is then named for the ones it copies; the counts cover all of the text.
- Surrogates and values beyond U+10FFFF in a lookup are explained in one row, above the other code points.
- The text is only what reaches the extension from the query field, which may not keep line breaks or other control characters as pasted.

## Test it

```sh
dupin ext test examples/extensions/unicode
```
