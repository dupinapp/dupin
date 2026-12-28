import { items as catalogue, storage } from 'dupin';
import type { Accessory, Actions, CatalogueItem, ItemsResult, Views } from 'dupin';

import { ISSUE, PULL, list, oneLine } from './gh.ts';
import { checksView, foundView, searchForm, searchRepository, showChecks } from './lookup.ts';

const GROUPS = {
	reviews: 'Review requests',
	authored: 'My pull requests',
	assigned: 'Assigned issues',
} as const;

type Group = keyof typeof GROUPS;

interface Entry {
	group: Group;
	url: string;
	title: string;
	status: string[];
}

interface Snapshot {
	at: number;
	entries: Entry[];
}

interface Result {
	title?: unknown;
	url?: unknown;
	isDraft?: unknown;
}

const TTL_SECONDS = 3600;

export async function items(): Promise<ItemsResult> {
	const saved = (await storage.list({ limit: 1 })).records[0]?.data as unknown as
		| Snapshot
		| undefined;
	const refresh: CatalogueItem = {
		id: 'refresh',
		title: 'Refresh from GitHub',
		subtitle: saved
			? `Saved items: ${saved.entries.length}`
			: 'Nothing saved yet. Reads your open work with gh',
		icon: 'sf:arrow.clockwise',
		accessories: saved ? [{ freshness: saved.at }] : [],
		actions: [{ title: 'Refresh from GitHub', run: 'refresh' }],
	};
	const find: CatalogueItem = {
		id: 'search',
		title: 'Search a repository',
		subtitle: 'Open issues and pull requests, by anyone',
		icon: 'sf:magnifyingglass',
		actions: [{ title: 'Search a repository', push: { view: 'search' } }],
	};
	return { ttl: TTL_SECONDS, items: [refresh, find, ...(saved?.entries ?? []).map(row)] };
}

export const views: Views = {
	search: searchForm,
	found: foundView,
	checks: checksView,
};

export const actions: Actions = {
	checks: showChecks,
	searchRepository,
	async refresh() {
		const reviews = await search('reviews', PULL);
		const authored = await search('authored', PULL);
		const failing = await search('failing', PULL);
		const assigned = await search('assigned', ISSUE);
		if (!reviews || !authored || !failing || !assigned) {
			return {
				type: 'toast',
				text: 'Could not read GitHub. Saved items are unchanged; check gh auth status.',
			};
		}
		const failed = new Set(failing.map(({ url }) => url));
		const entries = Object.entries({ reviews, authored, assigned }).flatMap(([group, results]) =>
			results.map(({ url, title, isDraft }): Entry => ({
				group: group as Group,
				url,
				title: oneLine(title) || 'Untitled',
				status: [
					isDraft === true ? 'draft' : undefined,
					failed.has(url) ? 'checks failed' : undefined,
				].filter((label): label is string => label !== undefined),
			})),
		);
		const snapshot: Snapshot = { at: Date.now(), entries };
		const previous = (await storage.list()).records;
		await storage.put(snapshot as unknown as Parameters<typeof storage.put>[0]);
		for (const { id } of previous) await storage.delete(id);
		catalogue.invalidate();
		return { type: 'refresh', toast: `Saved items from GitHub: ${entries.length}` };
	},
};

async function search(
	profile: string,
	link: RegExp,
): Promise<(Result & { url: string })[] | undefined> {
	const results = await list<Result>(profile);
	return results?.filter(
		(item): item is Result & { url: string } => typeof item.url === 'string' && link.test(item.url),
	);
}

function row(entry: Entry): CatalogueItem {
	const [, , , owner = '', name = '', , number = ''] = entry.url.split('/');
	const repository = `${owner}/${name}`;
	const reference = `${repository}#${number}`;
	return {
		id: `${entry.group}:${reference}`.slice(-128),
		title: entry.title,
		subtitle: `${GROUPS[entry.group]} · ${reference}`,
		keywords: [repository.slice(-64), number, ...entry.status],
		accessories: entry.status.map((tag): Accessory => ({ tag })),
		url: entry.url,
		actions: [
			{ title: 'Copy link', copy: entry.url },
			...(entry.group === 'assigned'
				? []
				: [{ title: 'Show checks', run: 'checks', data: entry.url, alternate: true }]),
			{ title: 'Refresh from GitHub', run: 'refresh' },
		],
	};
}
