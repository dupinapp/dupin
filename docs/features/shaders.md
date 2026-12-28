# Shaders

A backdrop shader is a WGSL file that animates behind the panel, covering both the query field and its results, while it is visible, much like Ghostty's `custom-shader` does behind a terminal.

<BackdropDemo>

On [dupin.app](https://dupin.app/docs/features/shaders/), this is an interactive panel you can type into, layered over the built-in and example shaders running in the browser.

</BackdropDemo>

## Open it

In **Settings → Appearance** (<kbd>⌘,</kbd> in the panel), pick a shader under **Backdrop**, or set `backdrop` in `config.jsonc`. The **Open** button on the **Shaders folder** row reveals the `shaders` folder beside `config.jsonc`.

## What you see

- **Backdrop** lists **Off**, **Flow**, the four example shaders, every `.wgsl` file in the `shaders` folder and every shader provided by an installed package.
- If a shader cannot be read or fails to compile, the panel displays the error each time it opens until the shader is fixed.

| Shader                                       | What it draws                                                   |
| -------------------------------------------- | --------------------------------------------------------------- |
| `flow` (built in)                            | The accent colour flowing as warped noise, swelling as you type |
| [Aurora](../../examples/shaders/aurora.wgsl) | Green and purple curtains of light with twinkling stars         |
| [Embers](../../examples/shaders/embers.wgsl) | Sparks rising from a flickering fire                            |
| [Snow](../../examples/shaders/snow.wgsl)     | Flakes drifting down in three parallax layers                   |
| [Matrix](../../examples/shaders/matrix.wgsl) | Columns of glyphs raining down, brightening as you type         |

## What you can do

| Key / action                               | What it does                                                                                                     |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------- |
| Pick an example in **Backdrop**            | Copies the example into the `shaders` folder (unless a copy is already there) and points `backdrop` at that copy |
| **Open** on the **Shaders folder** row     | Opens the `shaders` folder beside `config.jsonc`                                                                 |
| Save a `.wgsl` file, then press the hotkey | Loads and shows the updated shader                                                                               |
| Pick **Off**                               | Draws nothing and leaves the panel as plain glass                                                                |
| `dupin ext install github:someone/shaders` | Installs a package's shaders; see [Sharing shaders](#sharing-shaders)                                            |

## Notes

- Dupin reads the shader file each time the panel opens and recompiles it whenever its contents change. Until a broken file is fixed, Dupin keeps the last version that compiled, or falls back to `flow`. Package shaders are also resolved on each open, so updating or removing a package takes effect the next time you summon the panel.
- The backdrop holds still when **Reduce motion** is on in System Settings → Accessibility → Display.
- Shader files can be at most 32 KB.

## Configuration

```jsonc
{
	"backdrop": "shaders/aurora.wgsl", // "off", "flow", "ext:<package>/<shader>", or the path to a WGSL shader
}
```

| Key        | Default | Values                                                                                                                                                                                                                  |
| ---------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `backdrop` | `"off"` | `"off"`, `"flow"`, `"ext:<package>/<shader>"` for a shader provided by an installed package, or the path to a WGSL file; `~/` expands to the home directory, and relative paths are resolved relative to `config.jsonc` |

## Writing your own shader

Place a `.wgsl` file in the `shaders` folder beside `config.jsonc` (so Settings lists it) and define one function:

```wgsl
fn backdrop(p: vec2f, b: Backdrop) -> vec4f
```

`p` is the pixel's position in points from the panel's top-left corner. Return a straight (non-premultiplied) sRGB colour and alpha. Dupin premultiplies the result, clips it to the panel's corners and blends it over the glass and beneath the text.

`b` holds:

| Field       | Type    | Meaning                                                                                                      |
| ----------- | ------- | ------------------------------------------------------------------------------------------------------------ |
| `size`      | `vec2f` | The panel's size in points; its height changes with the number of results                                    |
| `time`      | `f32`   | Seconds since the panel opened (useful for entrance animations); frozen under Reduce Motion                  |
| `dark`      | `f32`   | 1 in a dark theme, 0 in a light one                                                                          |
| `accent`    | `vec3f` | The theme's accent colour, in sRGB                                                                           |
| `keystroke` | `f32`   | Seconds since the query last changed, capped at 10000; 10000 before the first change and under Reduce Motion |
| `query`     | `f32`   | Number of characters in the query                                                                            |
| `searching` | `f32`   | 1 while a search is running, 0 otherwise or under Reduce Motion                                              |
| `mode`      | `f32`   | 0 apps, 1 file names, 2 file contents, 3 Dictionary, 4 clipboard history, 5 calendar events                  |
| `field`     | `f32`   | The query field's height in points at the top of the panel; a steady unit to scale by                        |

> [!TIP]
> The shader runs for every pixel of the panel on every frame while the panel is visible, so keep loops short. The examples and the built-in [`flow.wgsl`](../../crates/dupin-shader/src/shaders/flow.wgsl) are good starting points.

<details>
<summary>Limits</summary>

- Dupin defines these identifiers too, so a shader cannot reuse them: `Backdrop`, anything starting with `dupin_`, and Rune's clip helpers (`clip_alpha`, `ramp`, `sd_rounded`, `sd_continuous`, `unpack_clip_radii` and `CONTINUOUS_K`).
- A shader can only read `b`; it cannot declare `override` constants or bind additional resources.
- Dupin validates each file against Metal's rendering rules and rejects shaders Metal cannot compile or draw, such as functions whose local arrays exceed the GPU's stack limit.
- A shader file can be at most 32 KB.

</details>

## Sharing shaders

Shaders are shared as packages, using the same mechanism as [extension distribution](./extension-distribution.md): a Git repository with a `package.json` whose `dupin` object lists shaders under `shaders`. A package without a `keyword` contributes only shaders, runs no code and needs no `main.js`:

```json
{
	"name": "neon-shaders",
	"version": "1.0.0",
	"keywords": ["dupin-extension"],
	"dupin": {
		"title": "Neon",
		"shaders": {
			"grid": { "title": "Neon Grid", "file": "grid.wgsl" }
		}
	}
}
```

Tag a version and add the `dupin-extension` topic so `dupin ext search` lists it; anyone can then install it with `dupin ext install github:someone/neon-shaders`. **Backdrop** then lists **Neon Grid**, and picking it sets `"backdrop": "ext:neon-shaders/grid"`. An extension with a `keyword` can contribute shaders the same way, alongside its code.

| Rule         | Limit                                                                                                                                        |
| ------------ | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Shaders      | Up to 16, each named with 1–64 lowercase letters, digits or hyphens                                                                          |
| `title`      | 1–80 characters                                                                                                                              |
| `file`       | A `.wgsl` file inside the package, at most 32 KB                                                                                             |
| No `keyword` | Cannot include code-only keys: `main`, `defaultSearch`, `emptyQuery`, `catalogueFirst`, `match`, `preferences`, `capabilities` or `provides` |

Shaders require no capabilities because they read only `b` and bind no resources. `dupin ext check <dir>` compiles each shader the same way the backdrop does and reports the first error with its file, line and column; installing only checks that each referenced file exists. See [Extension manifest](./extension-manifest.md#shaders) for the key itself.

<details>
<summary>Credits</summary>

Aurora and Embers are ported from [snedea/ghostty-themes](https://github.com/snedea/ghostty-themes) (MIT), Snow from [an0sunshy/ghostty-shaders](https://github.com/an0sunshy/ghostty-shaders) (MIT), and Matrix was written for Dupin. The ported shaders keep their MIT notices in their headers.

</details>

See [Appearance](./appearance.md) for themes, and [`examples/shaders`](../../examples/shaders) for the example files.
