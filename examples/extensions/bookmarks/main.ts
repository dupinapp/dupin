import { files, DupinError } from 'dupin';
import type { CatalogueItem, Items } from 'dupin';

const FILE_LIMIT = 2 * 1024 * 1024;
const BLANK = /[\p{C}\s\p{Default_Ignorable_Code_Point}\u2800]+/gu;
const LONE_SURROGATE = /(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]|[\uD800-\uDBFF](?![\uDC00-\uDFFF])/g;
const PART_ITEMS = 500;
const PART_BYTES = 1040000;
const CATALOGUE_BYTES = 7500000;
const MAX_BOOKMARKS = 3000;
const NOTICE_BYTES = 512;
const CURSOR = /^(\d+)\.(\d+)\.([a-z0-9]+)$/;

type Entry = readonly [id: string, title: string, url: string, folder: string, cost: number];

interface Snapshot {
	signature: string;
	entries: Entry[];
	omitted: number;
	capped: boolean;
}

let cached: Snapshot | undefined;

function cyrb53(text: string) {
	let h1 = 0xdeadbeef;
	let h2 = 0x41c6ce57;
	for (let index = 0; index < text.length; index++) {
		const code = text.charCodeAt(index);
		h1 = Math.imul(h1 ^ code, 2654435761);
		h2 = Math.imul(h2 ^ code, 1597334677);
	}
	h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909);
	h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909);
	return (4294967296 * (2097151 & h2) + (h1 >>> 0)).toString(36);
}

function web(value: unknown): string | undefined {
	if (
		typeof value !== 'string' ||
		value.length > 2048 ||
		/[^!-~]|[\\<>"`{}^|]|%(?![\da-f]{2})/i.test(value)
	)
		return undefined;
	const match = /^https?:\/\/([^:/?#]+)(?::(\d{1,5}))?(?:[/?#].*)?$/i.exec(value);
	if (!match || match[1].length > 253 || (match[2] && (+match[2] < 1 || +match[2] > 65535)))
		return undefined;
	const labels = match[1].split('.');
	return /^[a-z]/i.test(labels[labels.length - 1]) &&
		labels.every((label) => /^(?!xn--)[a-z\d](?:[a-z\d-]{0,61}[a-z\d])?$/i.test(label))
		? match[1]
		: undefined;
}

function label(value: unknown) {
	if (typeof value !== 'string') return '';
	let sliced = value.slice(0, 4096);
	if (sliced.length === 4096) {
		const code = sliced.charCodeAt(4095);
		if (code >= 0xd800 && code <= 0xdbff) sliced = sliced.slice(0, 4095);
	}
	return Array.from(sliced.replace(LONE_SURROGATE, ' ').replace(BLANK, ' ').trim())
		.slice(0, 120)
		.join('');
}

function key(value: unknown): string | undefined {
	return typeof value === 'string' && /^[a-z0-9-]{1,64}$/i.test(value) ? value : undefined;
}

function record(value: unknown): value is Record<string, unknown> {
	return !!value && typeof value === 'object' && !Array.isArray(value);
}

async function load(): Promise<Snapshot | undefined> {
	let document: unknown;
	let signature: string;
	try {
		const file = await files.read('bookmarks', '', { limit: FILE_LIMIT });
		if (file.truncated) return undefined;
		document = JSON.parse(file.text);
		signature = `${file.size}.${cyrb53(file.text)}`;
	} catch (error) {
		if (error instanceof DupinError || error instanceof SyntaxError) return undefined;
		throw error;
	}
	if (!record(document)) return undefined;
	const roots = document.roots;
	if (!record(roots)) return undefined;
	const entries: Entry[] = [];
	const seen = new Set<string>();
	let used = 0;
	let omitted = 0;
	let capped = false;
	function visit(node: unknown, folder: string, depth: number) {
		if (!record(node) || depth > 32) return;
		if (node.type === 'folder' && Array.isArray(node.children)) {
			const name = capped || entries.length >= MAX_BOOKMARKS ? '' : label(node.name);
			for (const child of node.children) visit(child, name || folder, depth + 1);
			return;
		}
		if (node.type !== 'url') return;
		const host = web(node.url);
		if (!host || typeof node.url !== 'string') return;
		const id = key(node.guid) ?? key(node.id);
		if (!id) return;
		const rowId = 'bookmarks-' + id;
		if (seen.has(rowId)) return;
		seen.add(rowId);
		if (capped || entries.length >= MAX_BOOKMARKS) {
			omitted += 1;
			return;
		}
		const name = label(node.name);
		const cost = 128 + 3 * name.length + 6 * folder.length + (name ? 3 : 4) * node.url.length;
		const entryCost = 256 + 3 * name.length + 6 * folder.length + (name ? 5 : 6) * node.url.length;
		if (used + entryCost > CATALOGUE_BYTES - NOTICE_BYTES) {
			capped = true;
			omitted += 1;
			return;
		}
		used += entryCost;
		entries.push([rowId, name || host, node.url, folder, cost]);
	}
	for (const root of Object.values(roots)) visit(root, '', 0);
	return { signature, entries, omitted, capped };
}

function parseCursor(value: string | null) {
	if (!value) return undefined;
	const match = CURSOR.exec(value);
	if (!match) return undefined;
	const position = Number(match[1]);
	if (!Number.isSafeInteger(position) || position < 0 || position > MAX_BOOKMARKS) return undefined;
	return { position, signature: `${match[2]}.${match[3]}` };
}

function toItem([id, title, url, folder]: Entry): CatalogueItem {
	return {
		id,
		title,
		subtitle: url,
		url,
		matchText: [folder, url].filter(Boolean).join(' '),
		accessories: folder ? [{ text: Array.from(folder).slice(0, 16).join('') }] : [],
	};
}

function leftOut(count: number, bySize: boolean): CatalogueItem {
	return {
		id: 'bookmarks:left-out',
		title: count === 1 ? '1 bookmark left out' : `${count} bookmarks left out`,
		subtitle: bySize
			? 'This file reached Dupin’s catalogue size limit.'
			: 'This file has more than 3,000 bookmarks.',
	};
}

export const items: Items = async (ctx) => {
	const parsed = parseCursor(ctx.cursor);
	let snapshot: Snapshot | undefined;
	if (ctx.reason === 'more' && parsed && cached?.signature === parsed.signature) {
		snapshot = cached;
	} else {
		cached = undefined;
		snapshot = await load();
	}
	if (!snapshot) return { items: [], ttl: 60 };
	const continuing =
		ctx.reason === 'more' && parsed?.signature === snapshot.signature && parsed.position > 0;
	const start = continuing ? parsed.position : 0;
	const slice: CatalogueItem[] = [];
	let budget = PART_BYTES;
	let index = start;
	while (index < snapshot.entries.length && slice.length < PART_ITEMS) {
		const entry = snapshot.entries[index];
		const cost = entry[4];
		if (cost > budget) break;
		budget -= cost;
		slice.push(toItem(entry));
		index += 1;
		if (budget <= NOTICE_BYTES) break;
	}
	const doneEntries = index >= snapshot.entries.length;
	const room = slice.length < PART_ITEMS && budget >= NOTICE_BYTES;
	let more = !doneEntries;
	let notice: CatalogueItem | undefined;
	if (doneEntries && snapshot.omitted > 0) {
		if (room) {
			notice = leftOut(snapshot.omitted, snapshot.capped);
			more = false;
		} else more = true;
	}
	cached = more ? snapshot : undefined;
	const cursor = `${index}.${snapshot.signature}`;
	if (continuing) {
		return notice
			? {
					type: 'update',
					prepend: [notice],
					...(slice.length ? { append: slice } : {}),
					cursor,
					more,
					ttl: 60,
				}
			: { type: 'update', append: slice, cursor, more, ttl: 60 };
	}
	const list = notice ? [notice, ...slice] : slice;
	return { items: list, cursor, more, ttl: 60 };
};
