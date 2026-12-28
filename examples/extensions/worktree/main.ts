import { exec } from 'dupin';
import type { Action, Actions, Item } from 'dupin';

type Payloads = { github: { url: string }; editor: { path: string }; terminal: { path: string } };

function directory(path: string): boolean {
	return (
		/^\/[^/]/.test(path) &&
		path.length <= 500 &&
		!/[\p{Cc}\p{Cf}\u2028\u2029]/u.test(path) &&
		!path
			.split('/')
			.slice(1)
			.some((part) => !part || part === '.' || part === '..')
	);
}

async function trees(root: string, words: string[]): Promise<Item[]> {
	const result = await exec.run('trees', { root });
	if (result.code !== 0 || result.truncated || !result.stdout?.endsWith('\0\0')) return [];
	const rows: Item[] = [];
	for (const record of result.stdout.split('\0\0')) {
		const [first, ...fields] = record.split('\0');
		if (
			!first.startsWith('worktree ') ||
			fields.some((field) => field === 'bare' || field.startsWith('prunable'))
		)
			continue;
		const path = first.slice(9);
		if (!directory(path)) continue;
		const branch = fields.find((field) => field.startsWith('branch refs/heads/'))?.slice(18);
		const label = branch ?? (fields.includes('detached') ? 'Detached HEAD' : '');
		if (
			!label ||
			/[\p{Cc}\p{Cf}\u2028\u2029]/u.test(label) ||
			!words.every((word) => [path, label].some((value) => value.toLowerCase().includes(word)))
		)
			continue;
		const title = root.split('/').at(-1) + ' · ' + label;
		if (encodeURIComponent(title).replace(/%../g, 'x').length > 512) continue;
		const actions = [
			{ title: 'Open in VS Code', run: 'editor', data: { path } },
			{ title: 'Open in Terminal', run: 'terminal', data: { path }, alternate: true },
			{ title: 'Copy Path', copy: path },
			...(branch ? [{ title: 'Copy Branch', copy: branch }] : []),
		] satisfies Action<Payloads>[];
		rows.push({ title, subtitle: path, actions });
		if (rows.length === 50) break;
	}
	return rows;
}

function repository(url: string): string | undefined {
	const match =
		/^https:\/\/github\.com\/([A-Za-z0-9][A-Za-z0-9-]{0,38})\/([A-Za-z0-9_.-]{1,100})(?:[/?#]\S*)?$/.exec(
			url,
		);
	const name = match?.[2]?.replace(/\.git$/, '');
	if (!match || !name || name === '.' || name === '..') return;
	return 'github.com/' + match[1] + '/' + name;
}

function matches(path: string, project: string): boolean {
	const lower = path.toLowerCase();
	if (project.startsWith('github.com/')) return lower.endsWith('/' + project);
	const segments = Math.max(2, project.split('/').length);
	return lower.split('/').slice(-segments).join('/').includes(project);
}

export async function search(query: string): Promise<Item[]> {
	if (query.includes('://')) {
		const repo = repository(query);
		if (!repo) return [];
		const actions = [
			{
				title: 'Find GitHub Worktrees',
				run: 'github',
				data: { url: 'https://' + repo },
				confirm: 'Search local worktrees for ' + repo + '?',
			},
		] satisfies Action<Payloads>[];
		return [{ title: 'Find GitHub Worktrees', subtitle: repo, actions }];
	}
	const [project, ...words] = query.toLowerCase().trim().split(/\s+/);
	if (!project) return [];
	const result = await exec.run('repositories');
	if (result.code !== 0 || result.truncated) throw new Error('Could not read the full ghq list');
	const roots = [
		...new Set(
			result.stdout?.split('\n').filter((path) => directory(path) && matches(path, project)),
		),
	];
	if (roots.length > 4)
		return [
			{
				title: 'Narrow the repository name or include its owner',
				subtitle: roots.length + ' matching repositories',
			},
		];
	return (await Promise.all(roots.map((root) => trees(root, words)))).flat().slice(0, 50);
}

async function open(profile: string, path: unknown) {
	if (
		typeof path === 'string' &&
		directory(path) &&
		(await exec.run(profile, { directory: path + '/' })).code === 0
	)
		return { type: 'hide' } as const;
	return { type: 'toast', text: 'Could not open the worktree folder' } as const;
}

export const actions = {
	github(data) {
		const url: unknown = data?.url;
		const query = typeof url === 'string' ? repository(url) : undefined;
		return query
			? { type: 'enter', command: 'worktree', query }
			: { type: 'toast', text: 'Choose a GitHub repository URL' };
	},
	editor: (data) => open('editor', data?.path),
	terminal: (data) => open('terminal', data?.path),
} satisfies Actions<Payloads>;
