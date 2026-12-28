import type { Item, Search } from 'dupin';

type Triple = [number, number, number];

const MAX_INPUT_LENGTH = 64;
const MAX_CHROMA = 1;
const NUMBER = String.raw`(\d+(?:\.\d+)?|\.\d+)`;
const HEX = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i;
const RGB_COMMAS = /^rgb\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\s*\)$/i;
const RGB_SPACES = /^rgb\(\s*(\d{1,3})\s+(\d{1,3})\s+(\d{1,3})\s*\)$/i;
const OKLCH = new RegExp(
	String.raw`^oklch\(\s*${NUMBER}(%?)\s+${NUMBER}\s+${NUMBER}(?:deg)?\s*\)$`,
	'i',
);

const toLinear = (value: number) =>
	value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
const fromLinear = (value: number) =>
	value <= 0.0031308 ? value * 12.92 : 1.055 * value ** (1 / 2.4) - 0.055;

function toOklch([red, green, blue]: Triple): Triple {
	const [r, g, b] = [toLinear(red / 255), toLinear(green / 255), toLinear(blue / 255)];
	const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
	const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
	const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
	const lightness = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
	const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
	const bee = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
	const chroma = Math.hypot(a, bee);
	const hue = ((Math.atan2(bee, a) * 180) / Math.PI + 360) % 360;
	return [lightness, chroma, hue];
}

function toRgb([lightness, chroma, hue]: Triple): { rgb: Triple; clipped: boolean } {
	const a = chroma * Math.cos((hue * Math.PI) / 180);
	const b = chroma * Math.sin((hue * Math.PI) / 180);
	const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
	const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
	const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
	const linear = [
		4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
		-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
		-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
	];
	const encoded = linear.map((value) => fromLinear(value) * 255);
	return {
		rgb: encoded.map((value) => Math.min(255, Math.max(0, Math.round(value)))) as Triple,
		clipped: encoded.some((value) => value < -0.5 || value >= 255.5),
	};
}

function parse(input: string): { rgb: Triple; oklch: Triple; clipped: boolean } | null {
	if (input.length > MAX_INPUT_LENGTH) return null;
	const hex = HEX.exec(input)?.[1];
	if (hex !== undefined) {
		const full = hex.length === 3 ? hex.replace(/./g, '$&$&') : hex;
		const rgb = [0, 2, 4].map((at) => Number.parseInt(full.slice(at, at + 2), 16)) as Triple;
		return { rgb, oklch: toOklch(rgb), clipped: false };
	}
	const match = RGB_COMMAS.exec(input) ?? RGB_SPACES.exec(input);
	const channels = match?.slice(1).map(Number) as Triple | undefined;
	if (channels !== undefined) {
		if (channels.some((value) => value > 255)) return null;
		return { rgb: channels, oklch: toOklch(channels), clipped: false };
	}
	const parts = OKLCH.exec(input);
	if (parts === null) return null;
	const lightness = Number(parts[1]) / (parts[2] === '%' ? 100 : 1);
	const chroma = Number(parts[3]);
	if (lightness > 1 || chroma > MAX_CHROMA) return null;
	const oklch: Triple = [lightness, chroma, Number(parts[4]) % 360];
	return { ...toRgb(oklch), oklch };
}

const rounded = (value: number, places: number) => Number(value.toFixed(places));

export const search: Search = (query) => {
	const colour = parse(query.trim());
	if (colour === null)
		return [
			{
				title: 'Not a colour yet',
				subtitle: 'Try #3b82f6, rgb(59 130 246) or oklch(62.3% 0.188 259.8)',
			},
		];
	const { rgb, oklch, clipped } = colour;
	const note = clipped ? ' · outside sRGB, channels clipped' : '';
	const [lightness, chroma, hue] = oklch;
	const shownChroma = rounded(chroma, 4);
	const shownHue = shownChroma === 0 ? 0 : rounded(hue, 2) % 360;
	const formats: [string, string, string][] = [
		['HEX', `#${rgb.map((value) => value.toString(16).padStart(2, '0')).join('')}`, note],
		['RGB', `rgb(${rgb.join(' ')})`, note],
		['OKLCH', `oklch(${rounded(lightness * 100, 2)}% ${shownChroma} ${shownHue})`, ''],
	];
	return formats.map(([format, value, suffix]): Item => ({
		title: value,
		subtitle: `${format}${suffix}`,
		text: value,
	}));
};
