import type { Item, Search } from 'dupin';

const CROCKFORD = '0123456789ABCDEFGHJKMNPQRSTVWXYZ';
const MAX_COUNT = 20;
const REQUEST = /^\s*([a-z]*)\s*(\d*)\s*$/i;

const below = (limit: number) => Math.floor(Math.random() * limit);

function uuid(): string {
	const bytes = Array.from({ length: 16 }, () => below(256));
	bytes[6] = (bytes[6]! & 0x0f) | 0x40;
	bytes[8] = (bytes[8]! & 0x3f) | 0x80;
	const hex = bytes.map((byte) => byte.toString(16).padStart(2, '0')).join('');
	return hex.replace(/^(.{8})(.{4})(.{4})(.{4})/, '$1-$2-$3-$4-');
}

function ulid(): string {
	let time = Date.now();
	let stamp = '';
	for (let at = 0; at < 10; at++) {
		stamp = CROCKFORD[time % 32] + stamp;
		time = Math.floor(time / 32);
	}
	return stamp + Array.from({ length: 16 }, () => CROCKFORD[below(32)]).join('');
}

const KINDS = [
	{ name: 'uuid', label: 'UUID v4', make: uuid, other: 'Copy Uppercase' },
	{ name: 'ulid', label: 'ULID', make: ulid, other: 'Copy Lowercase' },
];

export const search: Search = (query) => {
	const [, word = '', digits = ''] = REQUEST.exec(query) ?? [null, '?'];
	const kinds = KINDS.filter((kind) => kind.name.startsWith(word.toLowerCase()));
	const count = digits === '' ? 1 : Math.min(MAX_COUNT, Number(digits));
	if (kinds.length === 0 || count === 0)
		return [
			{ title: 'Type uuid or ulid, then how many', subtitle: `Such as ulid 5, up to ${MAX_COUNT}` },
		];
	return kinds.flatMap((kind) =>
		Array.from({ length: count }, (): Item => {
			const value = kind.make();
			const other = kind.name === 'uuid' ? value.toUpperCase() : value.toLowerCase();
			return {
				title: value,
				subtitle: `${kind.label} · not for secrets`,
				text: value,
				actions: [{ title: kind.other, copy: other, alternate: true }],
			};
		}),
	);
};
