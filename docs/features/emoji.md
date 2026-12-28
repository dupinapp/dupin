# Emoji & Symbols

Dupin lets you search for emoji and symbols by name or keyword, in English or Japanese.

## Open it

`emoji` <kbd>Space</kbd>, then type a name or keyword: `thumbs`, `euro`, `にっこり` or `日本`.

## What you see

- An "Emoji & Symbols" chip.
- With nothing typed, all characters organized by Unicode group, starting with Smileys & Emotion and ending with Text Symbols such as `€`, `→`, `±` and `≠`.
- Once you type, a single list ranked like apps, putting the emoji you pick most often for a query first.
- For the selected row: the character, its English and Japanese names, its Unicode code points and the keywords that match it.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/emoji/browse-dark.png" />
<img alt="Emoji &amp; Symbols before anything is typed: the Smileys &amp; Emotion group, with grinning face selected and its details shown." src="../images/emoji/browse-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/emoji/search-dark.png" />
<img alt="Emoji &amp; Symbols with “thumbs” typed: thumbs up selected with its name, Japanese name, code points and keywords, then thumbs down and crossed fingers." src="../images/emoji/search-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/emoji/clip-dark.webp" />
<img alt="Typing emoji and Space lists emoji with the first one's details; typing thumbs leaves Thumbs up and Thumbs down, with Thumbs up’s details." src="../images/emoji/clip-light.webp" width="680" />
</picture>

## What you can do

| Key / action                                                   | What it does                                                                          |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| <kbd>↩</kbd>                                                   | Copy the character and close the panel                                                |
| <kbd>→</kbd>, <kbd>⌘K</kbd>, <kbd>⌃K</kbd> or the Actions link | Show other actions for the character                                                  |
| **Copy**                                                       | Copy the character                                                                    |
| **Paste**                                                      | Paste it into the app you were using                                                  |
| **Copy 👍🏻 light skin tone**, and so on                         | For an emoji that takes a skin tone, copy it in each of the five tones, light to dark |
| **Send to…**                                                   | Pass the character to another feature, like any text result ([Send to](./send-to.md)) |
| <kbd>⌫</kbd> on an empty query                                 | Return to app search                                                                  |

Other keys: [Keys](../usage.md#keys).

## Notes

- Pasting requires Accessibility access; without it, the character is copied instead and a notice explains why ([Permissions](./permissions.md#extensions)).
- The list includes Emoji 15.1 (rendered on macOS 14.4 and later), with names and keywords from CLDR 45.
- Typing never runs extension code: Dupin keeps the full list in memory and matches it itself.

## Configuration

Emoji & Symbols is a [bundled extension](./extensions.md#bundled-extensions) named `emoji`. It ships inside Dupin and is on from the start, whether or not the extensions folder is on. Its switch is in Settings → Extensions; it has no `config.jsonc` key.

<details>
<summary>Group order</summary>

With nothing typed, the list starts with Smileys & Emotion and follows Unicode group order: People & Body, Animals & Nature, Food & Drink, Travel & Places, Activities, Objects, Symbols and Flags, followed by non-emoji Text Symbols such as `€`, `→`, `±` and `≠`.

</details>

<details>
<summary>Permissions</summary>

It declares one capability, `clipboard:paste`, which **Paste** requires and the bundled package holds by default. You can revoke it in Settings → Extensions, and Settings → Permissions lists it under Accessibility.

</details>

<details>
<summary>Changing it</summary>

To customize it (for example, to add custom keywords or characters), copy it into the extensions folder and edit it there:

```sh
dupin ext eject emoji
```

Your copy replaces the bundled package while the extensions folder is enabled; deleting it restores the bundled version. See [Extensions](./extensions.md#bundled-extensions) for how modified copies are handled.

</details>

<details>
<summary>How it is built</summary>

The package lives in [`extensions/emoji`](../../extensions/emoji). `main.ts` provides the list to Dupin via [`items()`](./extension-api.md#itemsctx) from `catalogue.ts`, which `scripts/generate.nu` generates from Unicode's `emoji-test.txt` and CLDR's English and Japanese annotations. Fully qualified emoji outside the Component group are listed once each; an emoji's five single-tone variants become its skin-tone actions, while mixed-tone variants are omitted. Text Symbols are the non-emoji, non-ASCII characters annotated by CLDR. `fixtures/` holds the [`dupin ext test`](./extension-testing.md#testing-and-rendering) replays covering browsing, English and Japanese searches, symbols and each action.

To update to a newer Unicode or CLDR release, run the generator with `--emoji` and `--cldr` and commit the generated output. Only target versions that the oldest supported macOS can render.

</details>
