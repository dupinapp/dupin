# Extension manifest

An extension's manifest is the `dupin` key of its `package.json`, keeping configuration for Dupin and JavaScript tooling in a single file. Dupin reads it as plain JSON before running any code.

```json
{
	"name": "word-count",
	"version": "0.1.0",
	"dupin": { "title": "Word Count", "keyword": "wc" }
}
```

| Key                    | Default   | Meaning                                                                                                                                                                                                    |
| ---------------------- | --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`                 | Required  | The extension's ID: 1–64 lowercase letters, digits or hyphens, unique among extensions. No npm scopes.                                                                                                     |
| `version`              | Required  | 1–32 characters without spaces.                                                                                                                                                                            |
| `dupin.title`          | Required  | Shown on the keyword chip and in Settings, up to 80 characters.                                                                                                                                            |
| `dupin.keyword`        | Required  | Up to 32 bytes, no spaces. Packages that only contribute [`shaders`](#shaders) omit this key, as does Calculator (which receives main-search input from a built-in), so a copy of Calculator omits it too. |
| `dupin.icon`           | None      | `sf:` and an SF Symbol's name, or an image file inside the folder; see [Icons](#icons).                                                                                                                    |
| `dupin.main`           | `main.js` | The module that exports `search` or `items`: a `.js`, `.mjs`, `.ts`, `.mts` or `.tsx` file inside the folder, such as `dist/index.js` or `src/main.ts`.                                                    |
| `dupin.defaultSearch`  | `false`   | `true` lists the package's [`items()`](./extension-api.md#itemsctx) catalogue in the [main search](./extension-api.md#the-main-search) too, ranked alongside apps.                                         |
| `dupin.emptyQuery`     | `false`   | `true` calls [`search`](./extension-api.md#searchquery-ctx) with an empty query as soon as the keyword is typed, for a package with something to show before anything is typed, such as upcoming events.   |
| `dupin.catalogueFirst` | `false`   | With both `items` and `search`, `true` lists [catalogue matches](./extension-api.md#itemsctx) under the keyword before running `search`.                                                                   |
| `dupin.match`          | `"fuzzy"` | `"words"` matches the catalogue the way a history is searched; see [Matching words](./extension-api.md#matching-words).                                                                                    |
| `dupin.preferences`    | None      | Choices every call receives as `ctx.preferences`; see [Preferences](#preferences).                                                                                                                         |
| `dupin.capabilities`   | None      | What the extension may ask to use; see [Extension capabilities](./extension-permissions.md).                                                                                                               |
| `dupin.provides`       | None      | Filters and kind actions for `advanced`; see [Advanced composition](./advanced.md#extensions).                                                                                                             |
| `dupin.shaders`        | None      | Backdrop shaders the package contributes; see [Shaders](#shaders).                                                                                                                                         |

> [!NOTE]
> Any other key inside `dupin` is an error. Every other key in `package.json`, such as `scripts`, `dependencies` or `devDependencies`, is ignored.

<details>
<summary>Folders and keywords Dupin skips</summary>

A folder whose `package.json` has no `dupin` key is not an extension, and Settings reports it as such. If an extension uses a keyword that another command already claims (`in`, a Dictionary alias, a web search keyword from `config.jsonc` or another extension), Settings reports the conflict and the extension is skipped; extensions never take a keyword from anything else. Web Search alone still lists its web searches without its keyword.

</details>

### Icons

`dupin.icon` sets the package's icon, shown on its keyword chip, in Settings → Extensions and on any of its rows in the main search that don't specify one. Set it to `sf:` followed by an SF Symbol name (1–64 ASCII letters, digits and dots, such as `sf:puzzlepiece.extension`), or to an image file inside the folder as an item's [`icon`](./extension-api.md#searchquery-ctx) accepts. A missing file, or a symlink that leads outside the folder, fails the package.

## Preferences

`"preferences"` declares up to 16 choices by name, each with a one-line `title` and a `default`:

```json
"preferences": {
	"project": { "title": "Project ID", "type": "text", "default": "" },
	"compact": { "title": "Compact rows", "type": "checkbox", "default": true },
	"range": { "title": "Range", "type": "select", "options": ["1d", "7d"], "default": "7d" },
	"count": { "title": "Rows", "type": "number", "min": 1, "max": 100, "default": 20 }
}
```

| `type`     | Takes                   |
| ---------- | ----------------------- |
| `text`     | `default`               |
| `checkbox` | `default`               |
| `select`   | `options`, `default`    |
| `number`   | `min`, `max`, `default` |

A `text` preference is a single line of up to 1,024 UTF-8 bytes. Empty strings are valid, including when clearing a non-empty default. Control characters and Unicode line and paragraph separators are rejected. Use it only for non-secret values. The extension receives the exact string, including spaces.

In Settings → Extensions, select the installed package, edit the field and press Return to save. To set the same value in `config.jsonc`, use `"extension_preferences": { "my-extension": { "project": "project-1" } }`. Names must match the package and its declared text field exactly. Saving the default in Settings removes the override, and removes the section once nothing is left in it. Saving also drops values for fields the package no longer declares. The values stay on this Mac.

Every `search`, `items`, action and event call receives them as `ctx.preferences`, frozen throughout. Changing preferences drops the catalogue, so the next use rebuilds it with the new values.

<details>
<summary>Where the values come from</summary>

A built-in feature that ships as a package reads these values from its Settings rows; other packages receive defaults for fields other than `text`. A shipped package for a built-in that reads `config.jsonc`, such as [Snippets](./snippets.md) and [Web searches](./web-searches.md), also receives that built-in's settings without declaring them (such as the list of snippets or web searches); a copy receives them only while unchanged.

</details>

## Shaders

`"shaders"` declares up to 16 [backdrop shaders](./shaders.md) by name, each with a `title` for Settings and the `.wgsl` `file` inside the package:

```json
"shaders": {
	"grid": { "title": "Neon Grid", "file": "shaders/grid.wgsl" }
}
```

Settings → Appearance lists them under **Backdrop**, and `config.jsonc` selects one with `"backdrop": "ext:<package>/<name>"`. A package without a `keyword` is a shader pack: Dupin never runs code from it, so it needs no `main` and may not declare `main`, `defaultSearch`, `emptyQuery`, `catalogueFirst`, `match`, `preferences`, `capabilities` or `provides`. [Sharing shaders](./shaders.md#sharing-shaders) has the rest.

## Modules and TypeScript

A module can import other `.js` or `.mjs` files inside its folder using relative paths that include the extension (`import { rows } from "./lib/rows.js"`), as well as `.ts`, `.mts` and `.tsx` files when `dupin.main` is TypeScript, plus the host module `dupin`. Nothing else resolves: no packages by name, no URLs, no absolute paths and no path or symlink that leads outside the folder.

TypeScript whose types can simply be erased runs as written; see [TypeScript without a build](#typescript-without-a-build). JSX, TypeScript that requires compilation and npm packages must be built on your machine: bundle the extension into a single JavaScript module with `dupin ext build`, which uses Rolldown. `dupin ext new <dir> --bundle` creates a package set up for this; see [Building a bundle](./extension-distribution.md#building-a-bundle). Dupin never type-checks and never runs a package manager or the package's scripts.

### TypeScript without a build

When `dupin.main` is a `.ts`, `.mts` or `.tsx` file, the package's TypeScript files are modules too, and the extension host erases their types during compilation. Nothing is type-checked; run `tsc --noEmit` for that.

- Import TypeScript files with their extension (`./util.ts`), which `allowImportingTsExtensions` lets `tsc` accept.
- Import types with `import type` or a `type` specifier. A type imported as a value is kept and fails to link, since nothing exports it; the scaffold's `verbatimModuleSyntax` and `erasableSyntaxOnly` make `tsc` and editors flag both mistakes.
- Declaration files (`.d.ts`, `.d.mts`) are not modules and are never compiled.
- With a JavaScript `dupin.main`, TypeScript files are ignored, so a bundled package can keep its sources beside the bundle.

Bundle with `dupin ext build` when the package uses npm packages, relies on syntax rejected below, or should ship as a single file; [Building a bundle](./extension-distribution.md#building-a-bundle) explains how to start or convert one.

<details>
<summary>What is erased</summary>

Each annotation, interface, type alias, type argument and other type-only construct is replaced with spaces of the same length while preserving line breaks, so error and stack-frame line and column numbers match the source and no source map is needed. Erasing a 2,000-line file takes about 1.3 ms.

Erased: type annotations and return types, `interface`, `type`, type parameters and arguments, `as`, `satisfies`, non-null `!`, `import type`, `export type` and `type` specifiers, `declare`, `abstract` classes and members, overload signatures, `?` and `!` on names, `public`, `private`, `protected`, `readonly` and `override` on class members, index signatures, `implements`, `this` parameters and namespaces that hold only types.

</details>

<details>
<summary>What needs a build</summary>

Rejected with `typescript-needs-build`, the file, line and column, and a hint: `enum` (`const` or regular, and `declare const enum`, whose uses a compiler inlines), a namespace or `module` holding values, parameter properties (`constructor(private x)`), decorators, JSX, `import x = require(…)` or `import A = B.C`, and `export =`. Each requires a compiler to produce JavaScript; replace it as the hint suggests, or bundle the package.

A `<T>value` assertion is rejected too, just as `erasableSyntaxOnly` rejects it: blanking out a type that ends a line after `return` would terminate the statement there. Write `value as T` instead. A module whose brackets nest more than 1,000 levels deep fails with `stack-limit` at the bracket that exceeds the limit.

</details>

## Wasm extensions

Dupin no longer runs WebAssembly extensions. A folder that still contains an `extension.toml` and no `package.json` with a `dupin` key is skipped, and Settings → Extensions and `dupin ext check` report `extension.toml: Wasm extensions were removed; port to JavaScript`.

<details>
<summary>Porting one</summary>

A `package.json` that isn't valid JSON or exceeds 64 KiB reports its own error instead, so a port in progress points to the line to fix. To port an extension, write its `search` function in JavaScript as [Extensions](./extensions.md#a-javascript-extension) shows, or start from `dupin ext new`; once `package.json` has a `dupin` key, any leftover `extension.toml` is ignored. Pushed views do not have a JavaScript equivalent yet.

</details>
