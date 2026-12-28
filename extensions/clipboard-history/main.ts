import { clipboard, items as catalogue, storage } from 'dupin';
import type {
	Action,
	ActionContext,
	ActionEffect,
	CatalogueItem,
	ClipboardChange,
	HostImage,
	ItemsContext,
	ItemsResult,
	Metadata,
	StoredRecord,
} from 'dupin';
import { decode, encode } from './cursor.ts';
import type { Cursor } from './cursor.ts';
import { clip, cyrb53, finderSize, lengthLabel, line, plural, utf8 } from './text.ts';

interface Preferences {
	mergeSeparator: 'newline' | 'comma' | 'space';
	retention: '1d' | '7d' | '30d' | '90d' | 'forever';
	includeImages: boolean;
	includeFiles: boolean;
	maxEntries: number;
}

type CopiedFile = {
	path: string;
	name: string;
	folder?: string;
	size?: number;
	handle?: string;
};

type Stored = (
	| { kind: 'text'; text: string; label?: string; source?: string }
	| { kind: 'image'; width: number; height: number; size: number; source?: string }
	| { kind: 'files'; files: CopiedFile[]; source?: string }
	| { kind: 'removed'; ids: string[] }
	| { kind: 'cleared' }
) & { copiedAt: number; seq?: number };

type Copy = Extract<Stored, { kind: 'text' | 'image' | 'files' }>;

const DAY_MS = 864e5;
const RETENTION_MS: Record<Preferences['retention'], number> = {
	'1d': DAY_MS,
	'7d': 7 * DAY_MS,
	'30d': 30 * DAY_MS,
	'90d': 90 * DAY_MS,
	forever: Infinity,
};
const TITLE_CHARS = 200;
const TITLE_BYTES = 512;
const SUBTITLE_BYTES = 2048;
const MATCH_BYTES = 64 * 1024;
const MAX_MERGE_BYTES = 1024 * 1024;
const FILE_BYTES = 4096;
const FILE_PATH_COPIES = 2;
const METADATA_BYTES = 512;
const MIN_TITLE_BYTES = 48;
const ROW_BYTES = 480;
const TYPICAL_MIN_ROW = ROW_BYTES + MIN_TITLE_BYTES + 32;
const LARGEST_MIN_ROW =
	ROW_BYTES + MIN_TITLE_BYTES + SUBTITLE_BYTES + FILE_PATH_COPIES * FILE_BYTES;
const PART_BYTES = 960 * 1024;
const CATALOGUE_BYTES = 8 * 1024 * 1024 - 256 * 1024;
const LOAD_BYTES = 6.5 * 1024 * 1024;
const PAGE = 200;
const PART_ROWS = 500;
const MAX_DELETES_PER_CALL = 150;
const MAX_HOST_CALLS = 256;
const MAX_TRIM = 100;
const RETENTION_RECHECK_SECONDS = 3600;

function preferences(context: { preferences: Readonly<Record<string, unknown>> }): Preferences {
	return context.preferences as unknown as Preferences;
}

function data(record: StoredRecord): Stored {
	return record.data as unknown as Stored;
}

function isCopy(stored: Stored): stored is Copy {
	return stored.kind === 'text' || stored.kind === 'image' || stored.kind === 'files';
}

function kept(stored: Stored, prefs: Preferences, cutoff: number): stored is Copy {
	return (
		isCopy(stored) &&
		stored.copiedAt >= cutoff &&
		(stored.kind !== 'image' || prefs.includeImages) &&
		(stored.kind !== 'files' || prefs.includeFiles)
	);
}

function cutoffOf(prefs: Preferences): number {
	return Date.now() - RETENTION_MS[prefs.retention];
}

interface View {
	title: string;
	subtitle: string;
	match: string;
	file?: string;
	image?: HostImage;
	metadata?: Metadata[];
}

const PICTURE = /\.(png|jpe?g|heic|heif|tiff?)$/iu;

function view(record: StoredRecord, copy: Copy): View {
	switch (copy.kind) {
		case 'text': {
			return {
				title: line(copy.text, TITLE_CHARS),
				subtitle: copy.label ?? lengthLabel(copy.text),
				match: copy.text,
			};
		}
		case 'image': {
			const dimensions = `${copy.width}×${copy.height}`;
			const shown = finderSize(copy.size);
			const blob = record.blobs[0]?.handle;
			return {
				title: `Image · ${dimensions} PNG`,
				subtitle: [shown, copy.source].filter(Boolean).join(' · '),
				match: [
					'image png',
					`${dimensions} ${copy.width}x${copy.height}`,
					shown,
					copy.source ?? '',
				].join('\n'),
				...(blob
					? {
							image: blob,
							metadata: details([
								['Dimensions', dimensions],
								['Size', shown],
								['Copied from', copy.source],
							]),
						}
					: {}),
			};
		}
		case 'files': {
			const [first] = copy.files;
			const file = utf8(first.path) <= FILE_BYTES ? first.path : undefined;
			const picture =
				file && first.handle && PICTURE.test(first.name)
					? { path: first.path, handle: first.handle }
					: undefined;
			const shown = first.size === undefined ? undefined : finderSize(first.size);
			const alone = copy.files.length === 1;
			return {
				title: copy.files.map((file) => file.name).join(', '),
				subtitle: alone
					? [first.folder, shown].filter(Boolean).join(' · ')
					: plural(copy.files.length, 'file', 'files'),
				match: copy.files.map((file) => file.path).join('\n'),
				file,
				...(picture ? { image: picture } : {}),
				...(picture && alone
					? {
							metadata: details([
								['Folder', first.folder],
								['Size', shown],
							]),
						}
					: {}),
			};
		}
	}
}

function details(entries: [string, string | undefined][]): Metadata[] {
	return entries.flatMap(([label, text]) => {
		const shown = text && clip(text.replace(/\p{Cc}/gu, ' '), METADATA_BYTES);
		return shown ? [{ label, text: shown }] : [];
	});
}

function imageCost(image: HostImage | undefined): number {
	if (image === undefined) return 0;
	return typeof image === 'string' ? utf8(image) : utf8(image.path) + utf8(image.handle);
}

function detailCost(image: HostImage | undefined, metadata: Metadata[] | undefined): number {
	if (!metadata) return 0;
	return (
		imageCost(image) +
		metadata.reduce((sum, entry) => sum + utf8(entry.label) + utf8(entry.text), 0)
	);
}

function fixedCost(shown: View): number {
	return (
		ROW_BYTES +
		utf8(clip(shown.subtitle, SUBTITLE_BYTES)) +
		FILE_PATH_COPIES * utf8(shown.file ?? '') +
		imageCost(shown.image) +
		detailCost(shown.image, shown.metadata)
	);
}

function minCost(shown: View): number {
	return fixedCost(shown) + Math.min(MIN_TITLE_BYTES, utf8(shown.title));
}

function cost(item: CatalogueItem): number {
	return (
		ROW_BYTES +
		utf8(item.title) +
		utf8(item.subtitle ?? '') +
		utf8(item.matchText ?? '') +
		FILE_PATH_COPIES * utf8(item.file ?? '') +
		imageCost(item.image) +
		detailCost(item.detail?.image, item.detail?.metadata)
	);
}

function row(record: StoredRecord, copy: Copy, shown: View, room: number): CatalogueItem | null {
	const fixed = fixedCost(shown);
	if (room < minCost(shown)) return null;
	const title = clip(shown.title, Math.min(TITLE_BYTES, room - fixed), TITLE_CHARS, '…');
	const matchText = clip(shown.match, Math.min(MATCH_BYTES, room - fixed - utf8(title)));
	const ref = { id: record.id };
	const needsFile = copy.kind === 'files' ? { needsFile: true } : {};
	const actions: Action[] = [
		{
			title: 'Copy',
			run: 'copy',
			data: copy.kind === 'text' ? { ...ref, kind: 'text' } : ref,
			...needsFile,
		},
		{ title: 'Paste', run: 'paste', data: ref, alternate: true, ...needsFile },
	];
	if (shown.file) actions.push({ title: 'Reveal in Finder', reveal: shown.file });
	actions.push(
		{
			title: 'Delete from History',
			run: 'remove',
			data: { id: record.id, version: record.version },
		},
		{ title: 'Clear History', run: 'clear', confirm: 'Clear the whole clipboard history?' },
	);
	return {
		id: record.id,
		time: copy.copiedAt,
		title,
		subtitle: clip(shown.subtitle, SUBTITLE_BYTES),
		...(matchText ? { matchText } : {}),
		...(shown.file ? { file: shown.file } : {}),
		...(shown.image ? { image: shown.image } : {}),
		...(shown.image && shown.metadata
			? { detail: { image: shown.image, metadata: shown.metadata } }
			: {}),
		actions,
	};
}

function discard(record: Victim) {
	return storage.delete(record.id, { ifVersion: record.version });
}

async function load(from: Cursor | null, prefs: Preferences): Promise<ItemsResult> {
	const cutoff = cutoffOf(prefs);
	const { checkpoint, entries } =
		from?.expectedRows !== undefined
			? { checkpoint: from.checkpoint, entries: from.expectedRows }
			: await storage.usage();
	const expected = Math.min(prefs.maxEntries, entries);
	let oldest = from?.oldestKept ?? Number.MAX_SAFE_INTEGER;
	let bytes = from?.rowBytes ?? 0;
	let listed = from?.listedRows ?? 0;
	let before = from?.storageCursor;
	const part = (from?.partsSent ?? 0) + 1;
	const rows: CatalogueItem[] = [];
	let partBytes = 0;
	let deletes = 0;
	let calls = from ? 0 : 2;
	let done = false;
	listing: while (calls < MAX_HOST_CALLS) {
		const limit = Math.min(
			PAGE,
			PART_ROWS - rows.length,
			Math.floor((PART_BYTES - partBytes) / LARGEST_MIN_ROW),
		);
		if (limit <= 0) break;
		const page = await storage.list({ before, limit });
		calls++;
		const shown: { record: StoredRecord; copy: Copy; view: View; min: number }[] = [];
		for (const record of page.records) {
			const stored = data(record);
			if (kept(stored, prefs, cutoff) && listed + shown.length < prefs.maxEntries) {
				const copyView = view(record, stored);
				shown.push({ record, copy: stored, view: copyView, min: minCost(copyView) });
			} else if (deletes < MAX_DELETES_PER_CALL && calls < MAX_HOST_CALLS) {
				await discard(record);
				calls++;
				deletes++;
			}
		}
		let pageReserve = shown.reduce((sum, entry) => sum + entry.min, 0);
		const later = Math.max(0, expected - listed - shown.length) * TYPICAL_MIN_ROW;
		for (const entry of shown) {
			pageReserve -= entry.min;
			const room = Math.min(
				PART_BYTES - partBytes - pageReserve,
				Math.max(entry.min, LOAD_BYTES - bytes - pageReserve - later),
				CATALOGUE_BYTES - bytes - pageReserve,
			);
			const item = row(entry.record, entry.copy, entry.view, room);
			if (!item) {
				done = true;
				break listing;
			}
			const spent = cost(item);
			rows.push(item);
			partBytes += spent;
			bytes += spent;
			listed++;
			oldest = Math.min(oldest, entry.copy.copiedAt);
		}
		before = page.next;
		if (!before) {
			done = true;
			break;
		}
	}
	const cursor: Cursor = done
		? { checkpoint, oldestKept: oldest, rowBytes: bytes }
		: {
				checkpoint,
				oldestKept: oldest,
				rowBytes: bytes,
				expectedRows: expected,
				listedRows: listed,
				partsSent: part,
				storageCursor: before,
			};
	const answer = { cursor: encode(cursor), more: !done, ttl: RETENTION_RECHECK_SECONDS };
	return from ? { ...answer, type: 'update', append: rows } : { ...answer, items: rows };
}

async function changes(cursor: Cursor, prefs: Preferences): Promise<ItemsResult | null> {
	const delta = await storage.changes(cursor.checkpoint);
	if (!delta || delta.entries > prefs.maxEntries) return null;
	const cutoff = cutoffOf(prefs);
	const shown: { record: StoredRecord; copy: Copy; view: View; min: number }[] = [];
	const removed = [...delta.removed];
	for (const record of delta.records) {
		removed.push(record.id);
		const stored = data(record);
		if (kept(stored, prefs, cutoff)) {
			const copyView = view(record, stored);
			shown.push({ record, copy: stored, view: copyView, min: minCost(copyView) });
		}
	}
	const prepend: CatalogueItem[] = [];
	let reserve = shown.reduce((sum, entry) => sum + entry.min, 0);
	let used = 0;
	let oldest = cursor.oldestKept;
	for (const entry of shown) {
		reserve -= entry.min;
		const room = Math.min(PART_BYTES - used, CATALOGUE_BYTES - cursor.rowBytes - used) - reserve;
		const item = row(entry.record, entry.copy, entry.view, room);
		if (!item) return null;
		used += cost(item);
		prepend.push(item);
		oldest = Math.min(oldest, entry.copy.copiedAt);
	}
	const next: Cursor = {
		checkpoint: delta.checkpoint,
		oldestKept: oldest,
		rowBytes: cursor.rowBytes + used,
	};
	return {
		type: 'update',
		prepend,
		remove: removed,
		cursor: encode(next),
		ttl: RETENTION_RECHECK_SECONDS,
	};
}

export async function items(ctx: ItemsContext): Promise<ItemsResult> {
	const prefs = preferences(ctx);
	const cursor = decode(ctx.cursor);
	if (ctx.reason === 'more' && cursor) return load(cursor, prefs);
	if (ctx.reason === 'invalidated' && cursor && cursor.oldestKept >= cutoffOf(prefs)) {
		const update = await changes(cursor, prefs);
		if (update) return update;
	}
	if (ctx.reason === 'expired' && cursor && cursor.oldestKept >= cutoffOf(prefs)) {
		return { type: 'update', cursor: ctx.cursor ?? undefined, ttl: RETENTION_RECHECK_SECONDS };
	}
	return load(null, prefs);
}

function stored(
	change: ClipboardChange,
	prefs: Preferences,
): { data: Copy; key: string; blob?: string } | null {
	const copiedAt = Date.now();
	const source = typeof change.source === 'string' ? change.source : undefined;
	switch (change.type) {
		case 'text':
		case 'url': {
			const text = change.type === 'text' ? change.text : change.url;
			if (!text.trim() || change.truncated) return null;
			const blob = change.type === 'text' ? change.blob : undefined;
			return {
				data: {
					kind: 'text',
					text: blob ? clip(text.trimStart(), MATCH_BYTES) : text,
					...(blob ? { label: lengthLabel(text) } : {}),
					copiedAt,
					source,
				},
				key: `text:${text.length}:${cyrb53(text)}`,
				blob,
			};
		}
		case 'image': {
			const { width, height, size, blob } = change as {
				width?: unknown;
				height?: unknown;
				size?: unknown;
				blob?: unknown;
			};
			if (!prefs.includeImages || typeof blob !== 'string') return null;
			if (typeof width !== 'number' || typeof height !== 'number' || typeof size !== 'number')
				return null;
			return {
				data: { kind: 'image', width, height, size, copiedAt, source },
				key: `image:${width}x${height}:${size}`,
				blob,
			};
		}
		case 'files': {
			if (!prefs.includeFiles || change.files.length === 0) return null;
			const files = change.files.map((file) => {
				const { path, name, folder, size, handle } = file as CopiedFile;
				return { path, name, folder, size, handle };
			});
			return {
				data: { kind: 'files', files, copiedAt, source },
				key: `files:${cyrb53(files.map((file) => file.path).join('\n'))}`,
			};
		}
	}
}

type Victim = Pick<StoredRecord, 'id' | 'version'>;

async function trim(maxEntries: number, remaining: number) {
	if (remaining < 3) return;
	const extra = (await storage.usage()).entries - maxEntries;
	if (extra <= 0) return;
	const limit = Math.min(MAX_TRIM, extra, remaining - 2);
	const oldest = await storage.list({ oldestFirst: true, limit });
	if (oldest.records.every((record) => isCopy(data(record)) && data(record).seq === undefined)) {
		for (const record of oldest.records.slice(0, Math.max(0, oldest.entries - maxEntries)))
			await discard(record);
		return;
	}
	let before: string | undefined;
	remaining -= 2;
	let copies = 0;
	let deletes = 0;
	do {
		if (remaining < 2) return;
		const page = await storage.list({ before, limit: PAGE });
		remaining--;
		for (const record of page.records) {
			if (isCopy(data(record)) && ++copies <= maxEntries) continue;
			await discard(record);
			if (++deletes === MAX_TRIM || --remaining === 0) return;
		}
		before = page.next;
	} while (before);
}

async function evictable(kind: Copy['kind'], budget: { remaining: number }): Promise<string[]> {
	const markers: string[] = [];
	const images: string[] = [];
	const others: string[] = [];
	let before: string | undefined;
	do {
		if (budget.remaining < 2) return [];
		const page = await storage.list({ before, limit: PAGE, oldestFirst: true });
		budget.remaining--;
		for (const record of page.records) {
			const stored = data(record);
			if (!isCopy(stored)) markers.push(record.version);
			else if (stored.kind === 'image') images.push(record.version);
			else if (kind !== 'image') others.push(record.version);
		}
		before = page.next;
	} while (before);
	return [...markers, ...images, ...others];
}

function quotaExceeded(error: unknown): boolean {
	return error instanceof Error && 'code' in error && error.code === 'quota-exceeded';
}

export const events = {
	async clipboard(
		change: ClipboardChange,
		ctx: { preferences: Readonly<Record<string, unknown>> },
	) {
		const prefs = preferences(ctx);
		const copy = stored(change, prefs);
		if (!copy) return;
		const budget = { remaining: MAX_HOST_CALLS - 1 };
		const options = { key: copy.key, blobs: copy.blob ? [copy.blob] : [] };
		try {
			try {
				await storage.put(copy.data, options);
			} catch (error) {
				if (!quotaExceeded(error)) throw error;
				const evict = await evictable(copy.data.kind, budget);
				if (!evict.length) throw error;
				budget.remaining--;
				await storage.put(copy.data, { ...options, evict });
			}
			await trim(prefs.maxEntries, budget.remaining);
		} catch (error) {
			if (copy.data.kind !== 'image' || !quotaExceeded(error)) throw error;
		} finally {
			catalogue.invalidate();
		}
	},
};

async function putBack(id: string): Promise<ActionEffect | null> {
	const record = await storage.get(id);
	const copy = record ? data(record) : undefined;
	if (!record || !copy || !isCopy(copy))
		return { type: 'toast', text: 'That copy is no longer in the clipboard history.' };
	switch (copy.kind) {
		case 'text':
			if (record.blobs.length)
				await clipboard.write({ type: 'text', blob: record.blobs[0].handle });
			else await clipboard.write({ type: 'text', text: copy.text });
			break;
		case 'image':
			await clipboard.write({ type: 'image', blob: record.blobs[0].handle });
			break;
		case 'files':
			await clipboard.write({
				type: 'files',
				files: copy.files.map(({ path, handle }) => ({ path, handle: handle ?? '' })),
			});
			break;
	}
	return null;
}

function decodeText(bytes: Uint8Array): string {
	const escapes = Array.from({ length: 256 }, (_, i) => '%' + i.toString(16).padStart(2, '0'));
	let result = '';
	let chunk = '';
	for (const byte of bytes) {
		if (chunk.length >= 12288 && (byte & 0xc0) !== 0x80) {
			result += decodeURIComponent(chunk);
			chunk = '';
		}
		chunk += escapes[byte];
	}
	return result + decodeURIComponent(chunk);
}

export const actions = {
	async merge(input: { ids?: unknown } | null, ctx: ActionContext): Promise<ActionEffect> {
		const ids = input?.ids;
		if (
			!Array.isArray(ids) ||
			ids.length < 2 ||
			ids.length > 64 ||
			ids.some((id) => typeof id !== 'string' || !id) ||
			new Set(ids).size !== ids.length
		)
			return { type: 'toast', text: 'Select 2 to 64 different text copies.' };
		const stale = {
			type: 'toast',
			text: 'The selected copies are no longer available.',
		} satisfies ActionEffect;
		const large = {
			type: 'toast',
			text: 'The combined text exceeds 1 MiB.',
		} satisfies ActionEffect;
		const prefs = preferences(ctx);
		const { checkpoint } = await storage.usage();
		const parts: string[] = [];
		let bytes = ids.length - 1;
		let oldest = Infinity;
		for (const id of ids) {
			const record = await storage.get(id);
			if (!record) return stale;
			const copy = data(record);
			if (
				!copy ||
				copy.kind !== 'text' ||
				!Number.isFinite(copy.copiedAt) ||
				!kept(copy, prefs, cutoffOf(prefs)) ||
				typeof copy.text !== 'string'
			)
				return stale;
			oldest = Math.min(oldest, copy.copiedAt);
			const [blob] = record.blobs;
			if (copy.label && !blob) return stale;
			bytes += blob ? blob.size : utf8(copy.text);
			if (bytes > MAX_MERGE_BYTES) return large;
			let text = copy.text;
			if (blob) {
				try {
					const raw = await storage.readBlob(blob.handle);
					if (raw.length !== blob.size) return stale;
					text = decodeText(raw);
				} catch {
					return stale;
				}
			}
			if (!text.trim()) return stale;
			parts.push(text);
		}
		if ((await storage.usage()).checkpoint !== checkpoint || oldest < cutoffOf(prefs)) return stale;
		const separator =
			prefs.mergeSeparator === 'comma' ? ',' : prefs.mergeSeparator === 'space' ? ' ' : '\n';
		await clipboard.writeText(parts.join(separator));
		return { type: 'hide' };
	},
	async copy({ id }: { id: string }): Promise<ActionEffect> {
		return (await putBack(id)) ?? { type: 'hide' };
	},
	async paste({ id }: { id: string }): Promise<ActionEffect> {
		return (await putBack(id)) ?? { type: 'paste' };
	},
	async remove(victim: Victim): Promise<void> {
		await discard(victim);
		catalogue.invalidate();
	},
	async clear(): Promise<ActionEffect> {
		await storage.clear();
		catalogue.invalidate();
		return { type: 'toast', text: 'Cleared the clipboard history' };
	},
};
