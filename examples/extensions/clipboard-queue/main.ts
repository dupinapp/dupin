import { clipboard, storage } from 'dupin';
import type { Action, ActionEffect, Actions, Item, StoredRecord } from 'dupin';

const LIMIT = 16;
const UNITS = 8192;
const LOCK_TTL = 60000;
const DAY_MS = 24 * 60 * 60 * 1000;

type Head = { id: string; version: string };

type Payloads = {
	add: null;
	paste: Head;
	discard: Head;
	retry: Head;
	clear: { versions: string[] };
};

interface Entry {
	record: StoredRecord;
	text: unknown;
	last: boolean;
	source?: string;
	expiresAt?: number;
	lock: boolean;
	at: number;
}

function valid(text: unknown): text is string {
	return typeof text === 'string' && text.length <= UNITS && !!text.trim() && !text.includes('\0');
}

function fields(value: unknown): Record<string, unknown> | undefined {
	if (typeof value !== 'object' || value === null || Array.isArray(value)) return undefined;
	return value as Record<string, unknown>;
}

function headOf(value: unknown): Head | undefined {
	const data = fields(value);
	if (!data || typeof data.id !== 'string' || !data.id) return;
	if (typeof data.version !== 'string' || !data.version) return;
	return { id: data.id, version: data.version };
}

function entry(record: StoredRecord): Entry {
	const data = record.data;
	if (typeof data === 'string') return { record, text: data, last: false, lock: false, at: 0 };
	const value = fields(data);
	if (value?.lock === true) {
		const at = typeof value.at === 'number' && Number.isFinite(value.at) ? value.at : -Infinity;
		return { record, text: undefined, last: false, lock: true, at };
	}
	if (value?.last === true) {
		const source = typeof value.source === 'string' && value.source ? value.source : undefined;
		const expiresAt =
			typeof value.expiresAt === 'number' && Number.isFinite(value.expiresAt)
				? value.expiresAt
				: undefined;
		return { record, text: value.text, last: true, source, expiresAt, lock: false, at: 0 };
	}
	return { record, text: undefined, last: false, lock: false, at: 0 };
}

async function queue() {
	const page = await storage.list({ oldestFirst: true, limit: 200 });
	const now = Date.now();
	const all = page.records.map(entry);
	const nonLock = all.filter((each) => !each.lock);
	const active = nonLock.filter((each) => !each.last);
	const activeIds = new Set(active.map((each) => each.record.id));
	const allLasts = nonLock.filter((each) => each.last);
	const isHidden = (each: Entry) =>
		Boolean(
			each.source &&
			(activeIds.has(each.source) || (each.expiresAt !== undefined && now >= each.expiresAt)),
		);
	const pending = allLasts.filter(isHidden);
	const committedLasts = allLasts.filter((each) => !isHidden(each));
	const visible = nonLock.filter((each) => !each.last || !isHidden(each));
	return {
		overflow: page.entries > page.records.length,
		records: visible.map((each) => each.record),
		active,
		pending,
		committedLasts,
		last: committedLasts.at(-1),
		lasts: allLasts,
	};
}

const changed = {
	type: 'refresh',
	toast: 'The queue changed. Choose again.',
} satisfies ActionEffect;

async function withLock(work: () => Promise<ActionEffect>): Promise<ActionEffect> {
	const now = Date.now();
	const ticket = await storage.put({ lock: true, at: now });
	try {
		const page = await storage.list({ oldestFirst: true, limit: 200 });
		if (page.entries > page.records.length) return changed;
		const locks = page.records.map(entry).filter((each) => each.lock);
		const mine = locks.findIndex((each) => each.record.id === ticket.id);
		if (mine < 0) return changed;
		let blocked = false;
		for (const prior of locks.slice(0, mine)) {
			if (now - prior.at < LOCK_TTL) {
				blocked = true;
			} else {
				await storage.delete(prior.record.id, { ifVersion: prior.record.version });
			}
		}
		if (blocked) return changed;
		return await work();
	} finally {
		await storage.delete(ticket.id, { ifVersion: ticket.version });
	}
}

function clearAction(versions: string[]): Action<Payloads> {
	return {
		title: 'Clear Queue',
		run: 'clear',
		data: { versions },
		confirm: 'Discard every item in the queue?',
	};
}

export async function search(query: string): Promise<Item[]> {
	const { active, last, records } = await queue();
	const rows: Item[] = [];
	const versions = records.map((record) => record.version);
	const subtitle = `${active.length} of ${LIMIT} queued`;
	const head = active[0];
	if (head) {
		const data = { id: head.record.id, version: head.record.version };
		const actions = [
			{ title: 'Paste Next', run: 'paste', data },
			{
				title: 'Discard Next',
				run: 'discard',
				data,
				confirm: 'Discard the next item without pasting?',
			},
			clearAction(versions),
		] satisfies Action<Payloads>[];
		rows.push({ title: 'Paste Next', subtitle, actions });
	}
	if (active.length < LIMIT) {
		const actions = [{ title: 'Add Clipboard Text', run: 'add' }] satisfies Action<Payloads>[];
		rows.push({ title: 'Add Clipboard Text', subtitle, actions });
	}
	if (last) {
		const data = { id: last.record.id, version: last.record.version };
		const actions = [
			{ title: 'Paste Last Again', run: 'retry', data },
			...(head ? [] : [clearAction(versions)]),
		] satisfies Action<Payloads>[];
		rows.push({
			title: 'Paste Last Again',
			subtitle: 'Retry the last paste if it did not land',
			actions,
		});
	}
	const needle = query.trim().toLowerCase();
	return rows.filter((row) => row.title.toLowerCase().includes(needle));
}

export const actions = {
	async add(): Promise<ActionEffect> {
		const clip = await clipboard.read();
		const text = clip?.type === 'url' ? clip.url : clip?.type === 'text' ? clip.text : undefined;
		if (!valid(text))
			return { type: 'toast', text: 'Copy non-blank text up to 8,192 UTF-16 units first.' };
		return withLock(async () => {
			if ((await queue()).active.length >= LIMIT) return changed;
			await storage.put(text);
			return { type: 'refresh', toast: 'Added to queue' };
		});
	},
	async paste(data): Promise<ActionEffect> {
		const expected = headOf(data);
		if (!expected) return { type: 'toast', text: 'Choose again.' };
		return withLock(async () => {
			const { active, lasts } = await queue();
			const [head] = active;
			if (!head || head.record.id !== expected.id || head.record.version !== expected.version)
				return changed;
			if (!valid(head.text))
				return { type: 'toast', text: 'Invalid queue item. Discard it to continue.' };
			const createdAt = Date.parse(head.record.createdAt);
			const expiresAt = Number.isFinite(createdAt) ? createdAt + DAY_MS : Date.now();
			const pending = await storage.put({
				text: head.text,
				last: true,
				source: head.record.id,
				expiresAt,
			});
			if (!(await storage.delete(head.record.id, { ifVersion: head.record.version }))) {
				await storage.delete(pending.id, { ifVersion: pending.version });
				return changed;
			}
			await storage.put({ text: head.text, last: true });
			await storage.delete(pending.id, { ifVersion: pending.version });
			for (const prior of lasts) {
				await storage.delete(prior.record.id, { ifVersion: prior.record.version });
			}
			await clipboard.writeText(head.text);
			return { type: 'paste' };
		});
	},
	async discard(data): Promise<ActionEffect> {
		const expected = headOf(data);
		if (!expected) return { type: 'toast', text: 'Choose again.' };
		return withLock(async () => {
			const { active, lasts } = await queue();
			const [head] = active;
			if (!head || head.record.id !== expected.id || head.record.version !== expected.version)
				return changed;
			for (const stale of lasts.filter((each) => each.source === head.record.id)) {
				await storage.delete(stale.record.id, { ifVersion: stale.record.version });
			}
			if (!(await storage.delete(head.record.id, { ifVersion: head.record.version })))
				return changed;
			return { type: 'refresh', toast: 'Discarded one item' };
		});
	},
	async retry(data): Promise<ActionEffect> {
		const expected = headOf(data);
		if (!expected) return { type: 'toast', text: 'Choose again.' };
		return withLock(async () => {
			const { last, lasts } = await queue();
			if (!last || last.record.id !== expected.id || last.record.version !== expected.version)
				return changed;
			if (!valid(last.text))
				return { type: 'toast', text: 'Invalid queue item. Clear the queue to continue.' };
			await storage.put({ text: last.text, last: true });
			for (const prior of lasts) {
				await storage.delete(prior.record.id, { ifVersion: prior.record.version });
			}
			await clipboard.writeText(last.text);
			return { type: 'paste' };
		});
	},
	async clear(data): Promise<ActionEffect> {
		const versions = fields(data)?.versions;
		if (
			!Array.isArray(versions) ||
			!versions.every((version): version is string => typeof version === 'string')
		)
			return changed;
		const expected = versions as string[];
		return withLock(async () => {
			const { overflow, records, pending, active, committedLasts } = await queue();
			if (
				overflow ||
				records.length !== expected.length ||
				records.some((record, index) => record.version !== expected[index])
			)
				return changed;
			for (const each of [...pending, ...active, ...[...committedLasts].reverse()]) {
				if (!(await storage.delete(each.record.id, { ifVersion: each.record.version })))
					return changed;
			}
			return { type: 'refresh', toast: 'Cleared queue' };
		});
	},
} satisfies Actions<Payloads>;
