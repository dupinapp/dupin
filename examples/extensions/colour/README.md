# Colour

Converts a colour between HEX, RGB and OKLCH.

| Keyword   | `colour`                                          |
| --------- | ------------------------------------------------- |
| Installed | No: an example; copy it to your extensions folder |

Type one colour after the keyword, and <kbd>↩</kbd> copies the selected format:

- `#3b82f6` or `#38f`
- `rgb(59 130 246)` or `rgb(59, 130, 246)`
- `oklch(62.3% 0.188 259.8)` or `oklch(0.623 0.188 259.8)`

## Limits

- Opaque sRGB only: no alpha, colour names, HSL, Display P3 or `none`.
- RGB channels are whole numbers from 0 to 255.
- OKLCH lightness is at most 1 (100%) and chroma at most 1.
- Input longer than 64 characters is refused.
- An OKLCH colour outside sRGB is clipped channel by channel and labelled. This is not CSS gamut mapping, so it can shift lightness and hue.
- Results are rounded: converting an OKLCH result back can differ slightly.
- A grey is written with a chroma and hue of 0.

The matrices are [Björn Ottosson's OKLab](https://bottosson.github.io/posts/oklab/).

## Test it

```sh
dupin ext test examples/extensions/colour
```
