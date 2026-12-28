# Recent items

With recent items enabled, Dupin lists your most-used apps and files before you start typing. This is off by default, keeping the panel empty until you type, as in Alfred.

## Open it

Turn on Settings → Search → **Show recent items** (`"show_recent": true`), then show the panel with an empty query.

## What you see

- Up to ten rows in total: first your pinned apps (in the order you pinned them), followed by apps and files from your usage history, ranked by recency and frequency. Use **Pin to Recent Items** and **Unpin from Recent Items** in an app's actions (<kbd>⌘K</kbd>) to manage pins.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/recent-items/recent-dark.png" />
<img alt="The panel before anything is typed, listing recent items: the Reports folder, Notes, Budget 2026.numbers, Calendar, Meeting notes.md and Maps." src="../images/recent-items/recent-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/recent-items/clip-dark.webp" />
<img alt="With nothing typed, the panel lists recent items: the Reports folder, Notes, Budget 2026.numbers and others; ↓ moves through them." src="../images/recent-items/clip-light.webp" width="680" />
</picture>

## What you can do

These rows have the regular app and [file actions](./file-actions.md); see [Keys](../usage.md#keys).

## Configuration

```jsonc
{
	"show_recent": true, // show recently and frequently used apps and files before typing; off by default
}
```

| Key           | Default | Meaning                                                                                                           |
| ------------- | ------- | ----------------------------------------------------------------------------------------------------------------- |
| `show_recent` | `false` | `true` lists recent items before typing; `false` keeps the panel empty. Settings → Search → **Show recent items** |
