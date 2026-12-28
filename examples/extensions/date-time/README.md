# Date and Time

Type `dt`, a space and a date, a time or an epoch number to see it as epoch seconds, epoch milliseconds and ISO 8601 in UTC, this Mac's time zone, London and Tokyo. <kbd>↩</kbd> copies the selected value. It works offline, with no dependencies and no capabilities.

## What it reads

| Query                                        | Meaning                                       |
| -------------------------------------------- | --------------------------------------------- |
| nothing, or `now`                            | The current time                              |
| `tokyo`, `london`                            | The current time, with that zone listed first |
| `next friday 3pm`                            | A day and a time in this Mac's time zone      |
| `tomorrow noon london`                       | A day and a time in London                    |
| `2026-12-31 23:59 tokyo`                     | A date and a time in Tokyo                    |
| `2026-03-29T12:00:00+09:00`                  | An exact instant, with `Z` or an offset       |
| `1700000000`, `1700000000000`, `0s`, `-1 ms` | Epoch seconds or milliseconds                 |
| `1700000000 to tokyo`                        | Any of the above, with Tokyo listed first     |

- A day is `today`, `tomorrow`, `yesterday`, a `YYYY-MM-DD` date or an English weekday. A day without a time means 00:00; a time without a day means today in the query's zone.
- `friday` and `this friday` are today if it is Friday, otherwise the coming one. `next friday` is the first Friday after today, and `last friday` the latest one before today. Each result names its weekday, so you can check which one you got.
- A time is `3pm`, `3:30 pm`, `15:00`, `noon` or `midnight`. `at` may go before it.
- A bare number of 9 to 11 digits is seconds and one of 12 to 14 digits is milliseconds. Any other length needs `s` or `ms`.
- A zone is `utc`, `local`, `london` (or `europe/london`) or `tokyo` (or `asia/tokyo`).
- The current time takes one zone, so `london to tokyo` is refused.

A time that the clocks skip over is reported as not existing. A time that happens twice gives both instants, under **Earlier** and **Later**.

## Support boundaries

Dupin's JavaScript has no `Intl`, so a package can't ask for another zone's offset.

- **Local** is this Mac's zone through `Date`, including its daylight saving changes, from 1970 to 2099. Dupin reads the zone when its extension host starts.
- **London** follows the rule in force since 1996: UTC+1 from 01:00 UTC on the last Sunday of March to 01:00 UTC on the last Sunday of October. **Tokyo** is UTC+9 all year. Both cover 1996 to 2099 and assume the law doesn't change.
- **UTC** and explicit offsets cover the years 0001 to 9999.

A zone's years are counted on its own clock, so 00:00 on 1 January 1996 in Tokyo is supported although UTC is still in 1995.

No other zones, month names, relative amounts such as `in 3 days`, numeric dates such as `03/04`, leap seconds or languages other than English.

## Check

```sh
dupin ext check .
dupin ext test .
```

The fixtures fix the clock and this Mac's zone, so their results don't depend on where or when they run.
