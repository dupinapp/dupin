import { DupinError, extensions } from 'dupin';
import type {
	Action,
	Actions,
	ExtensionChange,
	FoundRepository,
	InstalledExtension,
	Item,
	ListView,
	SearchContext,
	ViewContext,
	Views,
} from 'dupin';

const MAX_ROWS = 50;
const MAX_SOURCE_CHARS = 200;
const MAX_QUERY_CHARS = 200;
const MAX_DESCRIPTION_CHARS = 120;
const REMOTE_SOURCES = ['github:', 'https://'];

const STATE: Record<InstalledExtension['state'], string> = {
	installed: '',
	missing: 'its folder is gone',
	modified: 'its files changed since it was installed',
};

function restoreAction(changed: string[]): Action {
	const names = changed.join(', ');
	return {
		title: 'Restore',
		run: 'sync',
		data: {},
		confirm: `Restore ${names} from the commit each was installed from?`,
	};
}

function row(pkg: InstalledExtension, changed: string[]): Item {
	const name = pkg.name;
	const restore = pkg.state === 'installed' ? [] : [restoreAction(changed)];
	const facts = [
		pkg.version,
		pkg.keyword ? `keyword ${pkg.keyword}` : null,
		STATE[pkg.state] || null,
	];
	return {
		id: name,
		title: name,
		subtitle: facts.filter(Boolean).join(' · '),
		actions: [
			...restore,
			{ title: 'Update', run: 'update', data: { name } },
			{
				title: 'Remove',
				run: 'remove',
				data: { name },
				confirm: `Remove ${name}, with everything it was allowed and stored?`,
			},
		],
	};
}

type Found = {
	query: string;
	total: number;
	incomplete: boolean;
	repositories: {
		source: string;
		description: string;
		stars: number;
		name: string | null;
		version: string | null;
		requested: number;
		problem: string | null;
	}[];
};

function kept(repository: FoundRepository): Found['repositories'][number] {
	const pkg = repository.package;
	return {
		source: repository.source,
		description: (repository.description ?? '').slice(0, MAX_DESCRIPTION_CHARS),
		stars: repository.stars,
		name: pkg?.name ?? null,
		version: pkg?.version ?? null,
		requested: pkg?.requested.length ?? 0,
		problem: pkg ? null : (repository.problem ?? 'no package.json').slice(0, MAX_DESCRIPTION_CHARS),
	};
}

function findRow(query: string): Item[] {
	const terms = query.trim();
	if (!terms || terms.length > MAX_QUERY_CHARS) return [];
	return [
		{
			id: 'find',
			title: `Search GitHub for ${terms}`,
			subtitle: 'Repositories tagged dupin-extension; nobody reviewed them',
			actions: [{ title: 'Search GitHub', run: 'find', data: { query: terms } }],
		},
	];
}

function sourceOf(query: string): string | null {
	const source = query.trim();
	const remote = REMOTE_SOURCES.some((prefix) => source.startsWith(prefix));
	return remote && source.length <= MAX_SOURCE_CHARS ? source : null;
}

function originOf(source: string): string {
	const afterAuthority = source.startsWith('github:')
		? 'github:'.length
		: source.indexOf('/', 'https://'.length);
	const refStart = afterAuthority < 0 ? source.length : afterAuthority;
	const ref = source.slice(refStart).lastIndexOf('@');
	return ref < 0 ? source : source.slice(0, refStart + ref);
}

export async function search(query: string, _ctx: SearchContext): Promise<Item[]> {
	const wanted = query.trim().toLowerCase();
	const listed = await extensions.list();
	const changed = listed.filter((pkg) => pkg.state !== 'installed').map((pkg) => pkg.name);
	const source = sourceOf(query);
	const origin = source ? originOf(source) : null;
	const matched = listed
		.filter((pkg) =>
			source
				? pkg.source === origin
				: !wanted || pkg.name.includes(wanted) || pkg.keyword === wanted,
		)
		.map((pkg) => row(pkg, changed));
	const offerInstall = source && !listed.some((pkg) => pkg.source === origin);
	const install: Item[] = offerInstall
		? [
				{
					id: 'install',
					title: `Install ${origin}`,
					subtitle: 'Installing turns nothing on and grants nothing; you do both in Settings',
					actions: [
						{
							title: 'Install',
							run: 'install',
							data: { source },
							confirm: `Install from ${origin}?`,
						},
					],
				},
			]
		: [];
	const find = source ? [] : findRow(query);
	return [...install, ...matched, ...find].slice(0, MAX_ROWS);
}

function counted(count: number, noun: string): string {
	return `${count} ${noun}${count === 1 ? '' : 's'}`;
}

function foundRow(repository: Found['repositories'][number], installed: Set<string>): Item {
	const { source } = repository;
	const facts = [
		repository.name ? `${repository.name} ${repository.version}` : repository.problem,
		counted(repository.stars, 'star'),
		repository.requested ? `asks for ${counted(repository.requested, 'permission')}` : null,
		repository.description || null,
	];
	const item: Item = {
		id: source,
		title: source,
		subtitle: facts.filter(Boolean).join(' · '),
	};
	if (installed.has(source)) {
		item.accessories = [{ tag: 'installed' }];
		return item;
	}
	if (!repository.name) return item;
	item.actions = [
		{
			title: 'Install',
			run: 'install',
			data: { source },
			confirm: `Install from ${source}? Nobody reviewed it; installing turns nothing on and grants nothing.`,
		},
	];
	return item;
}

export const views: Views = {
	async found(ctx: ViewContext): Promise<ListView> {
		const found = ctx.state as unknown as Found;
		const installed = new Set((await extensions.list()).map((pkg) => pkg.source));
		const wanted = ctx.query.trim().toLowerCase();
		const items = found.repositories
			.filter((repository) => !wanted || repository.source.toLowerCase().includes(wanted))
			.map((repository) => foundRow(repository, installed));
		return {
			items,
			emptyText: found.incomplete
				? `GitHub found nothing for ${found.query} before it stopped`
				: `GitHub found nothing for ${found.query}`,
		};
	},
};

function failed(error: unknown): string {
	if (error instanceof DupinError) return error.message;
	throw error;
}

function described(change: ExtensionChange, done: string): string {
	const { package: pkg } = change;
	if (!change.changed) return `${pkg.name} is already up to date`;
	return `${done} ${pkg.name} ${pkg.version}`;
}

export const actions: Actions = {
	async find(data) {
		const { query } = data as { query: string };
		try {
			const found = await extensions.search(query);
			const state: Found = {
				query,
				total: found.total,
				incomplete: found.incomplete,
				repositories: found.repositories.map(kept),
			};
			return { type: 'push', view: 'found', title: `GitHub: ${query}`, state: { ...state } };
		} catch (error) {
			return { type: 'toast', text: failed(error) };
		}
	},
	async sync() {
		try {
			const synced = await extensions.sync();
			const restored = synced.restored.map((change) => change.package.name);
			const failures = synced.failed.map((failure) => `${failure.name}: ${failure.message}`);
			const said = [
				restored.length ? `Restored ${restored.join(', ')}` : 'Nothing to restore',
				...failures,
			];
			return { type: 'refresh', toast: said.join('; ') };
		} catch (error) {
			return { type: 'toast', text: failed(error) };
		}
	},
	async install(data) {
		const { source } = data as { source: string };
		try {
			const change = await extensions.install(source);
			return { type: 'refresh', toast: described(change, 'Installed') };
		} catch (error) {
			return { type: 'toast', text: failed(error) };
		}
	},
	async update(data) {
		const { name } = data as { name: string };
		try {
			const change = await extensions.update(name);
			return { type: 'refresh', toast: described(change, 'Updated') };
		} catch (error) {
			return { type: 'toast', text: failed(error) };
		}
	},
	async remove(data) {
		const { name } = data as { name: string };
		try {
			const removed = await extensions.remove(name);
			return {
				type: 'refresh',
				toast: `Removed ${removed.name}, with everything it was allowed and stored`,
			};
		} catch (error) {
			return { type: 'toast', text: failed(error) };
		}
	},
};
