import { exec } from 'dupin';
import type { Action, Actions, CatalogueItem, ItemsResult } from 'dupin';

const TTL_SECONDS = 30;
const MAX_ROWS = 500;
const MAX_TEXT = 120;
const MAX_MESSAGE_BYTES = 512;
const ID_START_CHARS = 8;
const IDENTIFIER = /^[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}$/i;
const LINE = /^(.+) \(([^()]+)\)$/;

type Payloads = { run: { id: string } };

type Shortcut = {
	id: string;
	name: string;
};

function utf8Bytes(text: string): number {
	let length = 0;
	for (const char of text) {
		const code = char.codePointAt(0) ?? 0;
		length += code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
	}
	return length;
}

const MAX_NAME_BYTES = MAX_MESSAGE_BYTES - utf8Bytes(' took too long, so Dupin stopped it');

function oneLine(value: unknown): string {
	const text = typeof value === 'string' ? value.replace(/[\p{Cc}\p{Cf}\s]+/gu, ' ').trim() : '';
	let cut = '';
	let chars = 0;
	let bytes = 0;
	for (const char of text) {
		const size = utf8Bytes(char);
		if (chars >= MAX_TEXT || bytes + size > MAX_NAME_BYTES) break;
		cut += char;
		chars += 1;
		bytes += size;
	}
	return cut;
}

function identifierKey(id: string): string {
	return id.toUpperCase();
}

function nameKey(name: string): string {
	return name.toLowerCase();
}

function identifierStart(id: string): string {
	return id.slice(0, ID_START_CHARS);
}

function parse(stdout: string): Shortcut[] {
	const found: Shortcut[] = [];
	const seen = new Set<string>();
	for (const line of stdout.split(/\r?\n/)) {
		const match = LINE.exec(line);
		if (!match) continue;
		const [, raw, id] = match;
		if (raw === undefined || id === undefined || !IDENTIFIER.test(id)) continue;
		const key = identifierKey(id);
		if (seen.has(key)) continue;
		seen.add(key);
		found.push({ id, name: oneLine(raw) || id });
	}
	return found;
}

async function list(): Promise<Shortcut[]> {
	const listed = await exec.run('list');
	if (listed.timedOut) throw new Error('macOS took too long to list your shortcuts');
	if (listed.truncated) throw new Error('The list of shortcuts is too long to read');
	if (listed.code !== 0) throw new Error("macOS couldn't list your shortcuts");
	return parse(listed.stdout ?? '');
}

function duplicatedNames(shortcuts: readonly Shortcut[]): Set<string> {
	const counts = new Map<string, number>();
	for (const { name } of shortcuts) {
		const key = nameKey(name);
		counts.set(key, (counts.get(key) ?? 0) + 1);
	}
	return new Set([...counts].filter(([, count]) => count > 1).map(([key]) => key));
}

function runAction(shortcut: Shortcut, duplicate: boolean) {
	const context = duplicate ? ` (${identifierStart(shortcut.id)})` : '';
	return {
		title: 'Run',
		run: 'run',
		data: { id: shortcut.id },
		confirm: `Run the shortcut “${shortcut.name}”${context}?`,
	} satisfies Action<Payloads>;
}

function row(shortcut: Shortcut, duplicate: boolean): CatalogueItem {
	const { id, name } = shortcut;
	const actions = [
		runAction(shortcut, duplicate),
		{ title: 'Copy Name', copy: name },
	] satisfies Action<Payloads>[];
	return {
		id,
		title: name,
		...(duplicate ? { subtitle: identifierStart(id) } : {}),
		icon: 'sf:square.stack.3d.up',
		actions,
	};
}

export async function items(): Promise<ItemsResult> {
	const shortcuts = (await list()).sort(
		(a, b) =>
			a.name.localeCompare(b.name) || identifierKey(a.id).localeCompare(identifierKey(b.id)),
	);
	const duplicates = duplicatedNames(shortcuts);
	const shown = shortcuts.slice(0, shortcuts.length > MAX_ROWS ? MAX_ROWS - 1 : MAX_ROWS);
	const items: CatalogueItem[] = shown.map((shortcut) =>
		row(shortcut, duplicates.has(nameKey(shortcut.name))),
	);
	const hidden = shortcuts.length - shown.length;
	if (hidden > 0)
		items.push({
			id: 'more',
			title: `${hidden} shortcuts left out`,
			subtitle: `Only the first ${shown.length} by name are listed`,
			icon: 'sf:ellipsis.circle',
		});
	return { items, ttl: TTL_SECONDS };
}

function target(data: unknown): string | undefined {
	if (typeof data !== 'object' || data === null || Array.isArray(data)) return;
	if (!('id' in data)) return;
	const id = data.id;
	return typeof id === 'string' && IDENTIFIER.test(id) ? id : undefined;
}

export const actions = {
	async run(data) {
		const id = target(data);
		if (id === undefined) return { type: 'toast', text: "That isn't a shortcut identifier" };
		const shortcuts = await list();
		const shortcut = shortcuts.find(
			(candidate) => identifierKey(candidate.id) === identifierKey(id),
		);
		if (shortcut === undefined) return { type: 'toast', text: 'That shortcut no longer exists' };
		const ran = await exec.run('run', { id: shortcut.id });
		const { name } = shortcut;
		if (ran.timedOut) return { type: 'toast', text: `${name} took too long, so Dupin stopped it` };
		return {
			type: 'toast',
			text: ran.code === 0 ? `Ran ${name}` : `${name} didn't finish`,
		};
	},
} satisfies Actions<Payloads>;
