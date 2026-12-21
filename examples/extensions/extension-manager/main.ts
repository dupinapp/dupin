import { DupinError, extensions } from 'dupin';
import type { Actions, ExtensionChange, InstalledExtension, Item, SearchContext } from 'dupin';

const MAX_ROWS = 50;
const MAX_SOURCE_CHARS = 200;
const REMOTE_SOURCES = ['github:', 'https://'];

const STATE: Record<InstalledExtension['state'], string> = {
	installed: '',
	missing: 'its folder is gone',
	modified: 'its files changed since it was installed',
};

function row(pkg: InstalledExtension): Item {
	const name = pkg.name;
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
	const source = sourceOf(query);
	const origin = source ? originOf(source) : null;
	const matched = listed
		.filter((pkg) =>
			source
				? pkg.source === origin
				: !wanted || pkg.name.includes(wanted) || pkg.keyword === wanted,
		)
		.map(row);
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
	return [...install, ...matched].slice(0, MAX_ROWS);
}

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
