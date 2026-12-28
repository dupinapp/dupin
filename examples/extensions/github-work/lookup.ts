import type { ActionContext, ActionEffect, Form, Item, ListView, ViewContext } from 'dupin';

import { ISSUE, PULL, REPOSITORY, list, oneLine } from './gh.ts';

const TERMS = /^[\p{L}\p{N}][\p{L}\p{N} _.#-]{0,99}$/u;
const BUCKETS = ['fail', 'pending', 'cancel', 'pass', 'skipping'];
const SHOWN = 30;

interface Check {
	name: string;
	bucket: string;
	link?: string;
}

interface Checks {
	url: string;
	total: number;
	checks: Check[];
}

interface Found {
	title: string;
	url: string;
}

interface Search {
	repository: string;
	found: Found[];
}

type State = Parameters<typeof JSON.stringify>[0];

export async function showChecks(url: unknown): Promise<ActionEffect> {
	if (typeof url !== 'string' || !PULL.test(url)) {
		return { type: 'toast', text: 'That is not a github.com pull request.' };
	}
	const results = await list<{
		name?: unknown;
		bucket?: unknown;
		workflow?: unknown;
		link?: unknown;
	}>('checks', { url }, [0, 1, 8]);
	if (!results?.length) {
		return {
			type: 'toast',
			text: 'No checks to show. There may be none, or gh could not read them.',
		};
	}
	const checks = results
		.map(({ name, bucket, workflow, link }): Check => ({
			name: oneLine([oneLine(workflow), oneLine(name)].filter(Boolean).join(' / '), 60) || 'Check',
			bucket: typeof bucket === 'string' && BUCKETS.includes(bucket) ? bucket : 'unknown',
			link:
				typeof link === 'string' &&
				link.length <= 200 &&
				/^https:\/\/github\.com\/[!-~]*$/.test(link)
					? link
					: undefined,
		}))
		.sort((a, b) => rank(a.bucket) - rank(b.bucket));
	const state: Checks = { url, total: checks.length, checks: checks.slice(0, SHOWN) };
	return { type: 'push', view: 'checks', title: 'Checks', state: state as State };
}

export function checksView({ state, query }: ViewContext): ListView {
	const { url, total, checks } = state as unknown as Checks;
	const rows: Item[] = checks
		.filter(({ name, bucket }) => matches(`${name} ${bucket}`, query))
		.map(({ name, bucket, link }) => ({
			title: name,
			accessories: [{ tag: bucket }],
			url: link ?? url,
			subtitle: link ? 'Opens the check on GitHub' : 'Opens the pull request',
		}));
	if (total > checks.length && !query) {
		rows.push({
			title: `${total - checks.length} more checks`,
			subtitle: 'Opens the pull request',
			url: `${url}/checks`,
		});
	}
	return { type: 'list', items: rows, emptyText: 'No matching checks' };
}

export function searchForm(): Form {
	return {
		type: 'form',
		title: 'Search a repository',
		submit: 'searchRepository',
		submitTitle: 'Search GitHub',
		fields: [
			{
				type: 'text',
				id: 'repository',
				title: 'Repository',
				placeholder: 'owner/name',
				required: true,
			},
			{
				type: 'text',
				id: 'terms',
				title: 'Words in the title',
				placeholder: 'open issues and pull requests',
				required: true,
			},
		],
	};
}

export async function searchRepository(values: ActionContext['state']): Promise<ActionEffect> {
	const fields = values as { repository?: unknown; terms?: unknown };
	const repository = String(fields.repository ?? '').trim();
	const terms = String(fields.terms ?? '').trim();
	const errors: Record<string, string> = {};
	if (!REPOSITORY.test(repository)) errors.repository = 'Write it as owner/name.';
	if (!TERMS.test(terms)) {
		errors.terms = 'Use up to 100 letters, numbers, spaces, “_”, “.”, “#” or “-”.';
	}
	if (Object.keys(errors).length) return { type: 'fieldErrors', errors };
	const results = await list<{ title?: unknown; url?: unknown }>('repository', {
		repository,
		terms,
	});
	if (!results) {
		return {
			type: 'toast',
			text: 'Could not search GitHub. Check the repository and gh auth status.',
		};
	}
	const prefix = `https://github.com/${repository}/`.toLowerCase();
	const found = results.flatMap(({ title, url }): Found[] =>
		typeof url === 'string' &&
		url.toLowerCase().startsWith(prefix) &&
		(PULL.test(url) || ISSUE.test(url))
			? [{ title: oneLine(title, 80) || 'Untitled', url }]
			: [],
	);
	const state: Search = { repository, found };
	return { type: 'push', view: 'found', title: 'Results', state: state as State };
}

export function foundView({ state, query }: ViewContext): ListView {
	const { repository, found } = state as unknown as Search;
	return {
		type: 'list',
		items: found
			.filter(({ title, url }) => matches(`${title} ${url.split('/').at(-1)}`, query))
			.map(({ title, url }) => ({
				title,
				subtitle: `${repository}#${url.split('/').at(-1)}`,
				accessories: [{ tag: PULL.test(url) ? 'pull request' : 'issue' }],
				url,
				actions: [{ title: 'Copy link', copy: url }],
			})),
		emptyText: 'Nothing open matches',
	};
}

function rank(bucket: string): number {
	const index = BUCKETS.indexOf(bucket);
	return index < 0 ? BUCKETS.length : index;
}

function matches(text: string, query: string): boolean {
	const haystack = text.toLowerCase();
	return query
		.toLowerCase()
		.split(/\s+/)
		.every((word) => haystack.includes(word));
}
