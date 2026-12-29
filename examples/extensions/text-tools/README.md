# Text Tools

Transforms text on the clipboard: formats JSON, fences or quotes Markdown, encodes or decodes a URL component, and extracts or masks digits. It declares `clipboard:read` and `clipboard:write`. Reading also needs macOS Paste from Other Apps access for Dupin. It asks for no storage, network, files or programs.

| Keyword   | `transform`                                       |
| --------- | ------------------------------------------------- |
| Installed | No: an example; copy it to your extensions folder |

Install with `dupin ext install ./examples/extensions/text-tools` from the repository root. Copy text or a URL, type `transform` followed by Space, filter by tool name and press Enter. The chosen action reads the current clipboard and replaces it with the result. Searches never read the clipboard. Dupin withholds copies that apps mark concealed, transient or auto-generated. Unmarked secrets look like ordinary text, so avoid transforming them.

- **Format JSON** indents valid JSON while preserving key order, duplicate keys and number spelling. Whitespace outside strings is written as spaces and LF line ends.
- **Markdown Code Block** chooses a fence longer than any run of backticks in the input. The input is kept as it is, including line ends; a line feed is added before the closing fence only when the input does not end with one.
- **Markdown Quote** prefixes each line and turns CRLF and CR line ends into LF.
- **URL Encode Component** and **URL Decode Component** process a single component. A plus sign decodes to a literal plus.
- **Regex Extract Numbers** lists runs of ASCII digits on separate lines. **Regex Mask Numbers** replaces each ASCII digit with a bullet (U+2022). Both use fixed patterns to bound matching time.
- **Regex Extract Matches** opens a form. Enter a case-sensitive pattern such as `ID-[0-9]+` and submit to replace the clipboard with one match per line. Use up to 64 UTF-16 code units. Literals, dots, character classes and escapes such as `\d` work. Only the final atom can repeat, using `+`. Groups, alternatives, anchors, word boundaries and other quantifiers are rejected before reading the clipboard. Matching work is bounded by the pattern length and the input limit.

## Limits

- Input and output are limited to 8,192 UTF-16 code units each. Emoji outside the basic plane count as two units, and combining characters count as written.
- Dupin's clipboard service may withhold text above its own limit (64 KiB by default) before the extension sees it.
- Withheld text, malformed input, NUL characters, missing matches and oversized results leave the clipboard unchanged.
- The text written to the clipboard is exactly the result, with no trimming or other changes beyond the transform named.
- Any clipboard history tool may retain the result.

Run `dupin ext test examples/extensions/text-tools` for fixture checks.
