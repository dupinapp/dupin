import { readdirSync } from 'node:fs';
import path from 'node:path';
import { repo } from '../site.ts';

const englishSections = [
	{
		title: 'Getting started',
		pages: ['usage.md', 'tutorial.md', 'configuration.md', 'features/keywords.md', 'uninstall.md'],
	},
	{ title: 'About', pages: ['philosophy.md', 'name.md', 'faq.md'] },
	{
		title: 'Built-in features',
		intro: 'Native to Dupin and always there.',
		pages: [
			'features/apps.md',
			'features/recent-items.md',
			'features/files.md',
			'features/folder-browsing.md',
			'features/file-actions.md',
			'features/send-to.md',
			'features/snapshots.md',
			'features/scripts.md',
			'features/hotkeys.md',
			'features/selected-text.md',
			'features/system-commands.md',
			'features/settings.md',
			'features/appearance.md',
			'features/shaders.md',
			'features/permissions.md',
			'features/storage.md',
			'features/sync.md',
			'features/updates.md',
			'features/telemetry.md',
			'features/advanced.md',
		],
	},
	{
		title: 'Bundled extensions',
		intro: 'Shipped with Dupin as extensions, each one yours to eject and change.',
		pages: [
			'features/calculator.md',
			'features/calendar.md',
			'features/clipboard.md',
			'features/dictionary.md',
			'features/emoji.md',
			'features/snippets.md',
			'features/web-searches.md',
			'features/maps.md',
			'features/running-apps.md',
			'features/contacts.md',
		],
	},
	{
		title: 'Example extensions',
		intro: "Working packages in the repository that don't ship with Dupin, to install or copy.",
		pages: [
			'features/processes.md',
			'features/ports.md',
			'features/repo.md',
			'features/window-management.md',
		],
	},
	{
		title: 'Your own extensions',
		intro: 'Write, install and test extensions of your own.',
		pages: [
			'features/extensions.md',
			'features/extension-manifest.md',
			'features/extension-api.md',
			'features/extension-permissions.md',
			'features/extension-testing.md',
			'features/extension-distribution.md',
		],
	},
	{
		title: 'Scripts and agents',
		intro: 'Drive Dupin from a terminal, a script or an AI agent.',
		pages: ['features/cli.md', 'features/mcp.md'],
	},
] as const satisfies readonly { title: string; intro?: string; pages: readonly string[] }[];

const docsRoot = path.resolve(import.meta.dirname, '../../../docs');
const markdownFiles = (relative = ''): string[] =>
	readdirSync(path.join(docsRoot, relative), { withFileTypes: true }).flatMap((entry) => {
		const child = path.posix.join(relative, entry.name);
		if (entry.isDirectory()) return markdownFiles(child);
		return entry.isFile() && entry.name.endsWith('.ja.md') ? [child] : [];
	});

const japaneseDocPaths = markdownFiles().sort();
const japaneseDocSet = new Set(japaneseDocPaths);
const japaneseSectionTitles: Record<string, string> = {
	'Getting started': 'はじめに',
	About: 'Dupinについて',
	'Built-in features': '組み込み機能',
	'Bundled extensions': '同梱拡張機能',
	'Example extensions': '拡張機能の例',
	'Your own extensions': '拡張機能の開発',
	'Scripts and agents': 'スクリプトとエージェント',
};
const translatedSections = englishSections
	.map((section) => ({
		title: japaneseSectionTitles[section.title] ?? section.title,
		pages: section.pages
			.map((page) => page.replace(/\.md$/, '.ja.md'))
			.filter((page) => japaneseDocSet.has(page)),
	}))
	.filter((section) => section.pages.length > 0);
const groupedJapanesePages = new Set(translatedSections.flatMap((section) => section.pages));
const otherJapanesePages = japaneseDocPaths.filter((page) => !groupedJapanesePages.has(page));

export const sections = [
	...englishSections,
	...translatedSections,
	...(otherJapanesePages.length > 0
		? [{ title: 'その他の日本語ドキュメント', pages: otherJapanesePages }]
		: []),
];

export type DocPath = string;

export const docPaths: readonly DocPath[] = [
	...englishSections.flatMap((section) => section.pages),
	...japaneseDocPaths,
];

const published = new Set<string>(docPaths);

export const isPublished = (path: string): path is DocPath => published.has(path);

export const docRoute = (path: DocPath) => {
	if (path.endsWith('.ja.md')) {
		const englishPath = path.replace(/\.ja\.md$/, '.md');
		return englishPath === 'usage.md'
			? '/ja/'
			: `/ja/docs/${englishPath.replace(/\.md$/, '')}/`;
	}
	return path === 'usage.md' ? '/docs/' : `/docs/${path.replace(/\.md$/, '')}/`;
};

export const markdownRoute = (path: DocPath) => {
	if (path.endsWith('.ja.md')) {
		const englishPath = path.replace(/\.ja\.md$/, '.md');
		return englishPath === 'usage.md'
			? '/ja.md'
			: `/ja/docs/${englishPath.replace(/\.md$/, '')}.md`;
	}
	return path === 'usage.md' ? '/docs.md' : `/docs/${path.replace(/\.md$/, '')}.md`;
};

export const githubUrl = (repoPath: string, kind: 'blob' | 'tree' = 'blob') =>
	`${repo}/${kind}/main/${repoPath}`;

export const docTitle = (source: string) => /^# (.+)$/m.exec(source)?.[1].trim() ?? 'Dupin';
