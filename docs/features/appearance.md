# Appearance

Appearance controls the panel's theme (palette, font and geometry) and the animated backdrop behind it.

## Open it

Open **Settings → Appearance** (<kbd>⌘,</kbd> in the panel), or set `theme` and `backdrop` in `config.jsonc`.

## What you see

- A scaled-down preview of the panel rendered as glass over a static wallpaper tinted with the palette's accent colour (the backdrop shader does not run in the preview), with **Light**, **Dark** and **System** to choose which appearance it shows.
- Menus for **Palette**, **Font**, **Font size**, **Width**, **Rows** and **Corners**, plus a **Reset** button.
- **Backdrop** (the shader behind the panel) and the **Shaders folder** row.

<AppearanceDemo>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/settings/appearance-dark.png" />
<img alt="Settings → Appearance: a theme preview with light, dark and system appearance, palette, font, width, rows and corners, then the backdrop and shaders folder." src="../images/settings/appearance-light.png" width="760" />
</picture>

On [dupin.app](https://dupin.app/docs/features/appearance/), this preview is interactive: the controls work in the browser, and picking a backdrop runs its shader live.

</AppearanceDemo>

## What you can do

| Key / action                  | What it does                                                                                     |
| ----------------------------- | ------------------------------------------------------------------------------------------------ |
| **Palette**                   | Picks the **Default**, **Ocean** or **Rose** palette; a palette set in JSONC shows as **Custom** |
| **Font**                      | Picks **System**, **Monospace** or an installed font family                                      |
| **Width**                     | Picks **Narrow**, **Regular** or **Wide**                                                        |
| **Rows**                      | Picks **Compact**, **Comfy** or **Spacious**                                                     |
| **Background opacity**        | Sets how much of the theme background covers Liquid Glass, from **0%** to **100%**               |
| **Corners**                   | Picks **Square**, **14** or **28**; shows **Relaunch to apply** until you relaunch               |
| **Reset**                     | Resets the theme to the default panel appearance                                                 |
| **Backdrop**                  | Picks **Off**, **Flow** or a shader; see [Backdrop](#backdrop)                                   |
| **Shaders folder** → **Open** | Opens the `shaders` folder beside `config.jsonc`                                                 |

## Notes

- Width, rows, palette, typography and background opacity apply live without clearing the search; corner radius requires a relaunch.
- The menus offer presets; use the slider or edit `config.jsonc` for exact background opacity values.
- The menus are locked only when a read-only `config.jsonc` sets `theme`; otherwise, edits are saved in Dupin's [encrypted storage](./storage.md).
- An invalid reload keeps the last valid configuration and shows an error.

## Configuration

```jsonc
{
	"backdrop": "off", // "off", "flow", "ext:<package>/<shader>", or the path to a WGSL shader
	"theme": {
		"panel_width": 680,
		"row_height": 72,
		"corner_radius": 14,
		"background_opacity": 45, // 0–100%; defaults to the current appearance
		"font_family": "monospace", // "system", "monospace", or an installed family's name
		"font_size": 18,
		"search_icon": "sf:sparkle", // "sf:" and an SF Symbol's name, or a few characters of text
		"light": {
			"background": "#E9F4FA",
			"accent": "#176EA6",
		},
		"dark": {
			"background": "#142734",
			"accent": "#176EA6",
		},
	},
}
```

| Key                                                                                                             | Range or values                                                                                                                        |
| --------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `backdrop`                                                                                                      | `"off"` (default), `"flow"`, a package's shader as `"ext:<package>/<shader>"`, or the path to a WGSL file; see [Shaders](./shaders.md) |
| `panel_width`                                                                                                   | 400–1200 points                                                                                                                        |
| `row_height`                                                                                                    | 52–100 points, and at least `3 * font_size + 7`                                                                                        |
| `corner_radius`                                                                                                 | 0–32 points; applies after a relaunch                                                                                                  |
| `background_opacity`                                                                                            | 0–100%; defaults to 45% and affects only the theme background over Liquid Glass                                                        |
| `font_family`                                                                                                   | `"system"` (San Francisco), `"monospace"` (SF Mono), or an installed font family                                                       |
| `font_size`                                                                                                     | 12–20 points                                                                                                                           |
| `search_icon`                                                                                                   | `"sf:magnifyingglass"` (default), `"sf:"` followed by an SF Symbol name, or up to 8 characters of text                                 |
| `theme.light`, `theme.dark`: `background`, `text`, `secondary`, `accent`, `selected_text`, `hover`, `separator` | `#RRGGBB`; any omitted colour uses the system palette                                                                                  |

## Backdrop

A shader can animate behind the panel, covering both the query field and its results, while it is visible, much like Ghostty's `custom-shader` does behind a terminal. `"off"` (the default) draws nothing and leaves the panel as plain glass. `"flow"` is the built-in shader, rendering the accent colour as warped noise that swells as you type. Settings also lists the example shaders and every `.wgsl` file in the `shaders` folder beside `config.jsonc`.

[Shaders](./shaders.md) covers the examples and how they load; see [Writing your own shader](./shaders.md#writing-your-own-shader) to make one.

## Themes

Themes are built in, so you can share the `theme` object without installing an extension. Omitting `theme` keeps the default panel and follows macOS light/dark appearance. Geometry values use integer points. When overriding the palette, choose contrasting colours for text and selection.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/appearance/ocean-dark.png" />
<img alt="The panel in a theme with a 400-point panel, monospace font and a blue tint, showing Search GitHub for dupin." src="../images/appearance/ocean-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/appearance/rose-dark.png" />
<img alt="The panel in a rose-tinted theme, showing Search GitHub for dupin." src="../images/appearance/rose-light.png" width="680" />
</picture>

<details>
<summary>Fonts and the palette</summary>

`font_family` accepts any font installed on your Mac using the name shown in Font Book (such as `"Menlo"`, `"JetBrains Mono"` or `"Hiragino Sans"`). A comma-separated list tries each font in order, CSS-style: `"Iosevka, JetBrains Mono"`. If none of the named fonts are installed, Dupin falls back to the system font. Settings → Appearance lists installed families in the Font menu; a name that only TOML can express stays listed and checked.

`search_icon` appears before the query field until a command chip replaces it. `"sf:sparkle"` draws that SF Symbol in the secondary text colour, vertically centred at every `font_size`; an unrecognized symbol name falls back to `"sf:magnifyingglass"`. Plain text is drawn in the theme's font, so glyphs and emoji such as `"⌕"` work too. Text is centred by its line metrics rather than its ink bounds, so a glyph that sits low in its line (like `⌕`) sits low beside the query.

The background remains a tint over Liquid Glass; headless rendering uses its opaque fallback.

</details>

<details>
<summary>Editing in Settings and reloads</summary>

Settings → Appearance shows a scaled-down preview of the panel in light, dark or system appearance, rendered as glass over a static wallpaper tinted with the palette's accent colour (the backdrop shader does not run in the preview), along with controls for palette, font and geometry presets. Edit TOML for exact values.

Changes follow the standard settings save and conflict handling, treating the theme section as a single setting for conflict detection. The menus are locked only when a read-only `config.jsonc` sets `theme`; otherwise, edits are saved in Dupin's encrypted storage. Invalid reloads keep the last valid configuration and show an error.

Width, rows, palette and typography apply live without clearing the search. Corner radius requires a relaunch because the pinned Rune version only sets native corners at window creation; the running panel keeps both its native and drawn corners at the launch radius.

</details>

<details>
<summary>Headless theme previews</summary>

For headless checks, copy one of `scripts/themes/{default,ocean,rose}.jsonc` to `$XDG_CONFIG_HOME/dupin/config.jsonc` under a temporary directory, then run:

```sh
target/debug/dupin --script scripts/themes/preview.json --realtime \
  --snap /tmp/theme.png --at mark:end --size 680x500 --scale 2
```

Use width 400 for Ocean and 900 for Rose. These fixtures disable hotkeys and updates; never point screenshot runs at your regular configuration. Headless renders show the same resolved palette, fonts and geometry using the material fallback.

</details>
