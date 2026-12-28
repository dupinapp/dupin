import type { Actions, Item, Search } from 'dupin';

const MAX_REFUSED = 3;
const MAX_HANDOFF_BYTES = 1024;
const NOT_ONE_LINE = /[\p{Cc}\p{Cs}\p{Zl}\p{Zp}]/u;

const NAMES: Record<number, string> = {
	0x0000: 'Null',
	0x0009: 'Tab',
	0x000a: 'Line feed',
	0x000d: 'Carriage return',
	0x001b: 'Escape',
	0x0020: 'Space',
	0x007f: 'Delete',
	0x0085: 'Next line',
	0x00a0: 'No-break space',
	0x00ad: 'Soft hyphen',
	0x034f: 'Combining grapheme joiner',
	0x061c: 'Arabic letter mark',
	0x180e: 'Mongolian vowel separator',
	0x2002: 'En space',
	0x2003: 'Em space',
	0x2009: 'Thin space',
	0x200a: 'Hair space',
	0x200b: 'Zero width space',
	0x200c: 'Zero width non-joiner',
	0x200d: 'Zero width joiner',
	0x200e: 'Left-to-right mark',
	0x200f: 'Right-to-left mark',
	0x2028: 'Line separator',
	0x2029: 'Paragraph separator',
	0x202a: 'Left-to-right embedding',
	0x202b: 'Right-to-left embedding',
	0x202c: 'Pop directional formatting',
	0x202d: 'Left-to-right override',
	0x202e: 'Right-to-left override',
	0x202f: 'Narrow no-break space',
	0x2060: 'Word joiner',
	0x2066: 'Left-to-right isolate',
	0x2067: 'Right-to-left isolate',
	0x2068: 'First strong isolate',
	0x2069: 'Pop directional isolate',
	0x3000: 'Ideographic space',
	0xfe0e: 'Text variation selector',
	0xfe0f: 'Emoji variation selector',
	0xfeff: 'Zero width no-break space',
};

const LOOKUP = /^\s*U\+[0-9a-f]{1,6}(\s+U\+[0-9a-f]{1,6})*\s*$/i;
const INVISIBLE = /[\p{Cc}\p{Cf}\p{Z}\p{Default_Ignorable_Code_Point}]/u;
const CATEGORIES: [RegExp, string][] = [
	[/\p{Cc}/u, 'Control (Cc)'],
	[/\p{Cf}/u, 'Format (Cf)'],
	[/\p{Zs}/u, 'Space separator (Zs)'],
	[/\p{Zl}/u, 'Line separator (Zl)'],
	[/\p{Zp}/u, 'Paragraph separator (Zp)'],
	[/\p{M}/u, 'Mark (M)'],
	[/\p{L}/u, 'Letter (L)'],
	[/\p{N}/u, 'Number (N)'],
	[/\p{P}/u, 'Punctuation (P)'],
	[/\p{S}/u, 'Symbol (S)'],
	[/\p{Co}/u, 'Private use (Co)'],
	[/\p{Cn}/u, 'Unassigned (Cn)'],
];

const hex = (value: number, width: number) => value.toString(16).toUpperCase().padStart(width, '0');
const label = (point: number) => `U+${hex(point, 4)}`;
const isInvisible = (char: string) => char !== ' ' && INVISIBLE.test(char);

function utf8(char: string): string[] {
	const encoded = encodeURIComponent(char);
	const bytes: string[] = [];
	for (let at = 0; at < encoded.length; at++) {
		if (encoded[at] === '%') {
			bytes.push(encoded.slice(at + 1, at + 3));
			at += 2;
		} else bytes.push(hex(encoded.charCodeAt(at), 2));
	}
	return bytes;
}

interface Refused {
	title: string;
	subtitle: string;
}

function refusal(point: number): Refused | undefined {
	if (point > 0x10ffff)
		return { title: `${label(point)} is beyond U+10FFFF`, subtitle: 'Not a code point' };
	if (point >= 0xd800 && point <= 0xdfff)
		return { title: `${label(point)} is a surrogate`, subtitle: 'Not a character on its own' };
	return undefined;
}

function read(query: string): { found: string[]; refused: Refused[] } {
	if (!LOOKUP.test(query)) return { found: Array.from(query), refused: [] };
	const found: string[] = [];
	const refused: Refused[] = [];
	for (const word of query.trim().split(/\s+/)) {
		const point = Number.parseInt(word.slice(2), 16);
		const reason = refusal(point);
		if (reason) refused.push(reason);
		else found.push(String.fromCodePoint(point));
	}
	return { found, refused };
}

const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? '' : 's'}`;

function refusedRow(refused: Refused[]): Item[] {
	if (refused.length < 2) return refused;
	const listed = refused.slice(0, MAX_REFUSED).map((each) => each.title);
	const more = refused.length - listed.length;
	return [
		{
			title: `${refused.length} values are not characters`,
			subtitle: [...listed, ...(more > 0 ? [`${more} more`] : [])].join(' · '),
		},
	];
}

function title(char: string, point: number): string {
	const name = NAMES[point];
	if (name !== undefined) return name;
	if (INVISIBLE.test(char)) return `Unnamed invisible ${label(point)}`;
	if (/\p{M}/u.test(char)) return `◌${char}`;
	return char;
}

function row(char: string): Item {
	const point = char.codePointAt(0)!;
	const category = CATEGORIES.find(([pattern]) => pattern.test(char))?.[1] ?? 'Other';
	const units = Array.from({ length: char.length }, (_, at) => hex(char.charCodeAt(at), 4));
	return {
		title: title(char, point),
		subtitle: [
			label(point),
			...(isInvisible(char) ? ['Invisible'] : []),
			category,
			`UTF-8 ${utf8(char).join(' ')}`,
			`UTF-16 ${units.join(' ')}`,
		].join(' · '),
		actions: [
			{ title: 'Copy Code Point', copy: label(point) },
			{ title: 'Copy Character', copy: char, alternate: true },
			{ title: 'Copy Escape', copy: `\\u{${hex(point, 1)}}` },
		],
	};
}

export const search: Search = (query, ctx) => {
	const { found, refused } = read(query);
	const refusals = refusedRow(refused);
	if (found.length === 0)
		return refusals.length > 0
			? refusals
			: [{ title: 'Type or paste text', subtitle: 'Or look up a code point, such as U+200B' }];
	const shown = found.slice(0, Math.max(0, ctx.limit - 1 - refusals.length));
	const bytes = found.reduce((total, char) => total + utf8(char).length, 0);
	const summary: Item = {
		title: `${plural(found.length, 'code point')}, ${found.filter(isInvisible).length} invisible`,
		subtitle: [
			plural(bytes, 'UTF-8 byte'),
			plural(found.join('').length, 'UTF-16 unit'),
			...(shown.length < found.length ? [`first ${shown.length} listed`] : []),
		].join(' · '),
		actions:
			shown.length === 0
				? []
				: [
						{
							title:
								shown.length < found.length
									? `Copy First ${plural(shown.length, 'Code Point')}`
									: 'Copy Code Points',
							copy: shown.map((char) => label(char.codePointAt(0)!)).join(' '),
						},
					],
	};
	return [...refusals, summary, ...shown.map(row)].slice(0, ctx.limit);
};

const refuse = (reason: string) => ({ type: 'toast' as const, text: `Can't inspect ${reason}` });

export const actions: Actions = {
	inspect(data) {
		const text = data !== null && typeof data === 'object' && 'text' in data ? data.text : null;
		if (typeof text !== 'string' || text === '') return refuse('a row without text');
		if (NOT_ONE_LINE.test(text)) return refuse('line breaks or control characters');
		if (text.length > MAX_HANDOFF_BYTES || utf8(text).length > MAX_HANDOFF_BYTES)
			return refuse(`more than ${MAX_HANDOFF_BYTES} bytes of text`);
		return { type: 'enter', command: 'unicode', query: text };
	},
};
