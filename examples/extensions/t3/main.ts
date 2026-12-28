import { DupinError, exec } from 'dupin';
import type { CatalogueItem, ItemsContext, ItemsResult } from 'dupin';

const ID =
	/^(?:[a-zA-Z0-9_][a-zA-Z0-9_-]{0,99}|mcp:[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}|mcp:launch:[0-9a-fA-F]{64})$/;

function thread(value: unknown, hosted: boolean): CatalogueItem | undefined {
	if (!value || typeof value !== 'object') return;
	const { threadId, title, link, waitingForInput } = value as Record<string, unknown>;
	if (
		typeof threadId !== 'string' ||
		!ID.test(threadId) ||
		typeof title !== 'string' ||
		!title.trim()
	)
		return;
	const label = [...title.replace(/[\p{C}\s]+/gu, ' ').trim()].slice(0, 128).join('');
	if (!label) return;
	const copyId = { title: 'Copy Thread ID', copy: threadId };
	const row: CatalogueItem = {
		id: threadId,
		title: label,
		subtitle: threadId,
		actions: [copyId],
	};
	if (waitingForInput === true) {
		row.accessories = [{ tag: 'Needs input' }];
		row.keywords = ['waiting', 'needs input'];
	}
	if (typeof link !== 'string' || link.length > 1024) return row;
	const href = /^\[.*\]\(([^()]+)\)$/.exec(link)?.[1] ?? /^<([^>]+)>$/.exec(link)?.[1] ?? link;
	const match =
		/^(?:https:\/\/app\.t3\.codes\/threads|t3-thread:\/\/v2)\/([A-Za-z0-9_][A-Za-z0-9_-]{0,127})\/([A-Za-z0-9_:%-]+)$/.exec(
			href,
		);
	if (!match) return row;
	let linkedId: string;
	try {
		linkedId = decodeURIComponent(match[2]);
	} catch {
		return row;
	}
	if (linkedId !== threadId) return row;
	const url =
		'https://app.t3.codes/threads/' +
		encodeURIComponent(match[1]) +
		'/' +
		encodeURIComponent(threadId);
	row.actions = [
		...(hosted ? [{ title: 'Open on app.t3.codes', open: url }] : []),
		{ title: 'Copy Thread Link', copy: href },
		copyId,
	];
	return row;
}

export async function items(ctx: ItemsContext): Promise<ItemsResult> {
	const { project, hosted } = ctx.preferences;
	if (project === '') return { items: [], ttl: 60 };
	if (
		typeof project !== 'string' ||
		(!ID.test(project) && !/^\/[^\p{C}\u2028\u2029]+$/u.test(project))
	)
		throw new Error('Enter a T3 project ID or absolute path in Settings');
	let result;
	try {
		result = await exec.run('threads', { project });
	} catch (error) {
		if (error instanceof DupinError && ['denied', 'revoked', 'os-denied'].includes(error.code))
			return { items: [{ id: 'denied', title: 'Access to T3 was denied' }], ttl: 10 };
		throw error;
	}
	if (result.code !== 0 || result.truncated || !result.stdout)
		throw new Error('Could not read the full T3 project thread list');
	const list: unknown = JSON.parse(result.stdout);
	if (!Array.isArray(list)) throw new Error('Expected a T3 thread list');
	const openHosted = typeof hosted === 'string' && hosted.trim().toLowerCase() === 'on';
	const rows = new Map<string, CatalogueItem>();
	for (const value of list) {
		const row = thread(value, openHosted);
		if (row && !rows.has(row.id)) rows.set(row.id, row);
		if (rows.size === 500) break;
	}
	return { items: [...rows.values()], ttl: 60 };
}
