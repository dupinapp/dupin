import { statSync } from 'node:fs';
import path from 'node:path';
import type { MarkdownNode, MarkdownTransformer } from '@ox-content/vite-plugin';
import { docRoute, githubUrl, isPublished } from './pages.ts';

const external = /^(?:[a-z][a-z0-9+.-]*:|\/\/|#)/i;

export const imageTypes: Readonly<Record<string, string>> = {
	'.png': 'image/png',
	'.webp': 'image/webp',
	'.mp4': 'video/mp4',
	'.svg': 'image/svg+xml',
	'.jpg': 'image/jpeg',
	'.jpeg': 'image/jpeg',
	'.gif': 'image/gif',
};

const isImage = (repoPath: string) => path.extname(repoPath).toLowerCase() in imageTypes;

function resolve(root: string, document: string, url: string) {
	if (!url || external.test(url)) {
		return undefined;
	}
	const [target, hash] = url.split(/(?=#)/, 2);
	const file = path.relative(root, path.resolve(path.dirname(document), target));
	if (file.startsWith('..')) {
		return undefined;
	}
	return { repoPath: file.split(path.sep).join('/'), fragment: hash ?? '' };
}

export const imageRoute = (repoPath: string) =>
	repoPath.startsWith('docs/images/') ? `/${repoPath}` : `/docs/files/${repoPath}`;

export function siteUrl(root: string, document: string, url: string): string {
	const resolved = resolve(root, document, url);
	if (!resolved) {
		return url;
	}
	let { repoPath, fragment } = resolved;
	if (document.endsWith('.ja.md') && repoPath.endsWith('.md') && !repoPath.endsWith('.ja.md')) {
		const translatedPath = repoPath.replace(/\.md$/, '.ja.md');
		const exists = statSync(path.join(root, translatedPath), { throwIfNoEntry: false })?.isFile();
		if (exists && isPublished(translatedPath.replace(/^docs\//, ''))) {
			repoPath = translatedPath;
		}
	}
	if (isImage(repoPath)) {
		return imageRoute(repoPath);
	}
	const docPath = repoPath.replace(/^docs\//, '');
	if (repoPath.startsWith('docs/') && isPublished(docPath)) {
		return docRoute(docPath) + fragment;
	}
	const directory = statSync(path.join(root, repoPath), { throwIfNoEntry: false })?.isDirectory();
	return githubUrl(repoPath, directory ? 'tree' : 'blob') + fragment;
}

const htmlUrl = /\b(src|srcset|href)="([^"]*)"/g;
const markdownUrl = /\]\(\s*<?([^)\s>]+)/g;

export function linkedImages(root: string, document: string, source: string): string[] {
	let inFence: string | undefined;
	const renderedSource = source
		.split('\n')
		.filter((line) => {
			const fence = /^\s*(`{3,}|~{3,})/.exec(line)?.[1];
			if (!inFence && fence) {
				inFence = fence[0];
				return false;
			}
			if (inFence && fence?.[0] === inFence) {
				inFence = undefined;
				return false;
			}
			return !inFence;
		})
		.join('\n')
		.replace(/(`+)(?!`)([\s\S]*?)(?<!`)\1(?!`)/g, '');
	const urls = [...renderedSource.matchAll(htmlUrl), ...renderedSource.matchAll(markdownUrl)].map(
		(match) => match.at(-1)!,
	);
	return urls.flatMap((url) => {
		const repoPath = resolve(root, document, url)?.repoPath;
		return repoPath && isImage(repoPath) && !repoPath.startsWith('docs/images/') ? [repoPath] : [];
	});
}

export function docsLinks(root: string): MarkdownTransformer {
	return {
		name: 'dupin-docs-links',
		transform(ast, { filePath }) {
			const visit = (node: MarkdownNode): void => {
				if (typeof node.url === 'string') {
					node.url = siteUrl(root, filePath, node.url);
				}
				if (node.type === 'html' && typeof node.value === 'string') {
					node.value = node.value.replace(
						htmlUrl,
						(_, attribute: string, url: string) => `${attribute}="${siteUrl(root, filePath, url)}"`,
					);
				}
				node.children?.forEach(visit);
			};
			visit(ast);
			return ast;
		},
	};
}
