# Calculator

Dupin evaluates calculations and converts units or currencies as you type.

## Open it

Type a calculation in app search.

| Try                                       | For                                            |
| ----------------------------------------- | ---------------------------------------------- |
| `12*3`, `2^10`, `(1+2)/3`, `15% of 200`   | Arithmetic                                     |
| `5 km to mi`, `100 f to c`, `1 GiB in MB` | Units                                          |
| `100 USD to JPY`, `€50 in GBP`, `10 GBP`  | Currencies, when on (`10 GBP` converts to EUR) |

## What you see

- The answer above app results, with commas every three digits in the whole part of a decimal number (`1,073.741824 MB`).
- For currencies, the exchange rates' observation date, marked as cached if they have not been refreshed in the past 12 hours.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calculator/arithmetic-dark.png" />
<img alt="The panel with “12*3” typed and its answer, 36." src="../images/calculator/arithmetic-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calculator/units-dark.png" />
<img alt="The panel with “5 km to mi” typed and the answer, approx. 3.1068559612 mi." src="../images/calculator/units-light.png" width="680" />
</picture>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../images/calculator/clip-dark.webp" />
<img alt="Typing 12*3 shows 36 as the first result; ⌘A and typing “5 km to mi” converts it to 3.11 miles." src="../images/calculator/clip-light.webp" width="680" />
</picture>

## What you can do

| Key / action | What it does                                                          |
| ------------ | --------------------------------------------------------------------- |
| <kbd>↩</kbd> | Copy the number without commas, units or the approximation label      |
| **Send to…** | Pass the copyable number to another feature ([Send to](./send-to.md)) |

Other keys: [Keys](../usage.md#keys).

## Notes

- Currency conversion is off by default. When on, Dupin downloads exchange rates in the background; the request contains no search text.
- Only input containing a digit reaches the calculator, so names and words never do.
- A comma is a thousands separator only in groups of three (`1,000 + 1`); a decimal comma (`1,5 + 2`) is not evaluated.

## Configuration

```jsonc
{
	"calculator": true, // show calculations and unit conversions in app search
	"calculator_currency": false, // allow downloading exchange rates when Calculator is on
}
```

| Key                   | Default | Meaning                                                                                |
| --------------------- | ------- | -------------------------------------------------------------------------------------- |
| `calculator`          | `true`  | Show calculator results; changes apply immediately. Settings → Search → **Calculator** |
| `calculator_currency` | `false` | Convert currencies in app search. Settings → Search → **Currency conversion**          |

<details>
<summary>Exchange rates</summary>

Dupin checks the European Central Bank's public reference feed in the background at most once every 12 hours and passes the rates to the calculator; the extension never accesses the network. The request contains no search text.

Offline, the calculator uses the last valid rates and shows their observation date. It labels rates as cached if they have not been refreshed in the past 12 hours. Rates are stored in `~/Library/Caches/Dupin/calculator`, or in `$XDG_CACHE_HOME/dupin/calculator` when that variable is set.

</details>

<details>
<summary>How it works</summary>

Calculator is a [bundled extension](./extensions.md#bundled-extensions) (`calculator`) that evaluates each expression using Dupin's built-in calculator. Dupin only sends it what you type in the main search when the input contains a digit, so names and words never reach it.

Settings → Extensions lists it as a built-in command with its `query` and `calculator` grants; revoking either stops it from responding. Run `dupin ext eject calculator` to copy it to your extensions folder for customization. A modified copy sees nothing you type until you enable it and grant it `query` in Settings → Extensions.

</details>
