# Calendar

Dupin lists and searches your calendar events.

## Open it

`cal` <kbd>Space</kbd>, or an [alias](./keywords.md#aliases) for `calendar`, once **Calendar search** is on.

## What you see

- With nothing typed, up to 30 events over the next seven days.
- Any joinable timed meeting that is currently under way or starts within 15 minutes appears first under **Now** or **Next**, so `cal` <kbd>Space</kbd> <kbd>↩</kbd> joins it. If multiple meetings qualify, the one starting closest to now comes first.
- When you type search terms (in any order), the events whose title or location match them, from 30 days ago to 90 days ahead.
- Events grouped under day headings (Today, Tomorrow, then weekday and date); a typed search lists events that have ended last, under Earlier.
- Each event's time in your Mac's local time zone, along with its calendar name.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calendar/upcoming-dark.png" />
<img alt="Calendar search before anything is typed: events under Today, Tomorrow and a weekday heading, each with its time and calendar; Design review is tagged Google Meet." src="../images/calendar/upcoming-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calendar/join-dark.png" />
<img alt="Calendar search with Standup, a meeting under way with a Google Meet call, first under Now and selected, above the events under Today and Tomorrow." src="../images/calendar/join-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calendar/clip-dark.webp" />
<img alt="Typing cal and Space enters Calendar search, listing upcoming events by day; ↓ moves between events and skips the headings." src="../images/calendar/clip-light.webp" width="680" />
</picture>

## What you can do

| Key / action                  | What it does                                                                              |
| ----------------------------- | ----------------------------------------------------------------------------------------- |
| <kbd>↑</kbd> <kbd>↓</kbd>     | Move between events, skipping the headings                                                |
| <kbd>↩</kbd>                  | Join the event's call (**Join Meeting**), or open the event in Calendar if it has no call |
| <kbd>⌘↩</kbd>                 | Open an event with a call in Calendar (**Open in Calendar**)                              |
| <kbd>→</kbd> or <kbd>⌘K</kbd> | List the event's actions                                                                  |

Other keys: [Keys](../usage.md#keys).

## Notes

- Off by default.
- Needs Full Access to Calendars. Dupin requests it when you enable Calendar search in Settings, or on first use if you enabled it in `config.jsonc`; you can also request it in Settings → Permissions. If access is denied, the panel and the permission row open System Settings → Privacy & Security → Calendars; invoke `cal` again after granting access there.
- Calendar results stay out of Snapshots and search history.
- **Join Meeting** opens the link that joins the event's Google Meet, Zoom, Microsoft Teams, FaceTime or Webex call. Dupin checks the event's URL, location and notes, in that order, and tags the row with the meeting provider. Only `https` links to those services qualify, so other links in the notes (such as an agenda or dial-in page) are never offered; events with calls on other services show only **Open in Calendar**. For long notes, Dupin scans the first and last 8 KiB, where invitations typically place the meeting link.
- Dupin uses an undocumented Calendar link. If Calendar cannot resolve an event or recurring occurrence, it may open without selecting it.

## Configuration

```jsonc
{
	"calendar": {
		"enabled": true, // reserves the cal keyword
	},
}
```

| Key                | Default | Meaning                                                                                                                                          |
| ------------------ | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `calendar.enabled` | `false` | Turns Calendar search on and reserves the `cal` keyword; turning it off removes the command immediately. Settings → Search → **Calendar search** |

Calendar has a second switch in Settings → Extensions, which enables or disables the `calendar` package like any other extension. `cal` responds only while both switches are on.

<details>
<summary>The two switches</summary>

**Calendar search** controls whether the command and its keyword exist; the package switch controls whether the extension can run. With Calendar search on and the package off, `cal` reports that Calendar search isn't available, and the package's row shows that it is off.

</details>

<details>
<summary>How rows show time</summary>

An event already under way appears under Today. Under a day heading, each row shows only the time, or “All day”. An event that spans multiple days, or is listed under Earlier, also shows its dates (including the year if it isn't the current year).

</details>

## How it works

<details>
<summary>The bundled extension</summary>

Calendar search is the [bundled extension](./extensions.md#bundled-extensions) `calendar`, a TypeScript package in [`extensions/calendar`](../../extensions/calendar) that ships inside Dupin.app. It runs under the `cal` keyword only while **Calendar search** is on. Settings → Extensions lists it as a built-in command, showing its source, package switch and grant, as described in [Configuration](#configuration). It reads events through the [`calendar` capability](./extension-permissions.md#calendar), which the bundled package holds from the start for 30 days back and 90 days ahead, and formats them itself. macOS Calendars access is still requested by Dupin, as described above, never by the extension.

The calendar service matches your typed words against each event's title and location, sending only matching events to the extension on each keystroke. Because JavaScript in the extension host has no `Intl`, the service also passes each event's day, time and dates formatted for your Mac's locale and time zone, along with the URL for **Open in Calendar**. Dupin reads the event's notes itself to find the meeting link and never passes the notes or the link (which may contain a passcode) to the extension: only the provider name and a [held link](../capability-broker.md#held-links) for **Join Meeting**, which Dupin opens when you select it.

</details>

<details>
<summary>Changing it</summary>

To change how events are listed, copy the package into the extensions folder and edit it:

```sh
dupin ext eject calendar
```

While the extensions folder is enabled, your copy handles `cal` in place of the bundled package (still gated by **Calendar search**), as described in [Overriding a built-in](./extensions.md#overriding-a-built-in). Once it differs from the bundled package, it is treated as a third-party extension: the panel asks you to enable it and grant it permission to read calendars before it shows any events. Delete the copy to revert to the bundled version. Run `dupin ext test` to replay the package's [fixtures](./extension-testing.md#fixtures) in `extensions/calendar/fixtures`.

</details>
