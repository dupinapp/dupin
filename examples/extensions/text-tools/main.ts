import { clipboard } from 'dupin';
import type { Action, ActionEffect, Actions, Form, Item, Views } from 'dupin';

const LIMIT = 8192;

type ToolName =
	| 'Format JSON'
	| 'Markdown Code Block'
	| 'Markdown Quote'
	| 'URL Encode Component'
	| 'URL Decode Component'
	| 'Regex Extract Numbers'
	| 'Regex Mask Numbers';

type Payloads = {
	transform: { tool: ToolName };
	extract: { pattern: string };
};

const EXTRACT = 'Regex Extract Matches';
const PATTERN_ERROR =
	'Use up to 64 characters with literals, character classes, dots and an optional final +.';

function formatJson(text: string): string {
	JSON.parse(text);
	const tokens = text.match(/"(?:[^"\\]|\\.)*"|[^\s"{}[\],:]+|[{}[\],:]/gu) ?? [];
	let depth = 0;
	let result = '';
	let previous = '';
	for (const token of tokens) {
		const closing = token === '}' || token === ']';
		const afterOpen = previous === '{' || previous === '[';
		if (closing) depth--;
		if ((closing && !afterOpen) || (afterOpen && !closing) || previous === ',')
			result += '\n' + '  '.repeat(depth);
		result += token === ':' ? ': ' : token;
		if (result.length > LIMIT) throw new RangeError();
		if (token === '{' || token === '[') depth++;
		previous = token;
	}
	return result;
}

function codeBlock(text: string): string {
	let width = 3;
	for (const match of text.matchAll(/`+/gu)) width = Math.max(width, match[0].length + 1);
	const fence = '`'.repeat(width);
	return fence + '\n' + text + (text.endsWith('\n') ? '' : '\n') + fence;
}

function quote(text: string): string {
	return text
		.split(/\r\n|[\r\n]/u)
		.map((line) => '> ' + line)
		.join('\n');
}

const TOOLS: readonly (readonly [ToolName, (text: string) => string | undefined])[] = [
	['Format JSON', formatJson],
	['Markdown Code Block', codeBlock],
	['Markdown Quote', quote],
	['URL Encode Component', encodeURIComponent],
	['URL Decode Component', decodeURIComponent],
	['Regex Extract Numbers', (text) => text.match(/\d+/gu)?.join('\n')],
	['Regex Mask Numbers', (text) => text.replace(/\d/gu, '•')],
];

export function search(query: string): Item[] {
	const rows: Item[] = TOOLS.map(([name]) => {
		const actions = [
			{ title: name, run: 'transform', data: { tool: name } },
		] satisfies Action<Payloads>[];
		return { title: name, subtitle: 'Replace clipboard text', actions };
	});
	const actions = [{ title: EXTRACT, push: { view: 'pattern' } }] satisfies Action<Payloads>[];
	rows.push({
		title: EXTRACT,
		subtitle: 'Enter a pattern to extract one match per line',
		actions,
	});
	return rows.filter((row) => row.title.toLowerCase().includes(query.trim().toLowerCase()));
}

export const views = {
	pattern(): Form {
		return {
			type: 'form',
			title: EXTRACT,
			fields: [
				{ type: 'text', id: 'pattern', title: 'Pattern', required: true, placeholder: 'ID-[0-9]+' },
			],
			submit: 'extract',
			submitTitle: 'Replace Clipboard Text',
		};
	},
} satisfies Views;

function compile(pattern: string): RegExp | undefined {
	if (!pattern || pattern.length > 64) return;
	let inClass = false;
	let atoms = 0;
	for (let i = 0; i < pattern.length; i++) {
		const ch = pattern[i];
		if (inClass) {
			if (ch === '\\') {
				if (i + 1 >= pattern.length) return;
				i++;
			} else if (ch === ']') {
				inClass = false;
				atoms++;
			}
			continue;
		}
		if (ch === '[') {
			inClass = true;
			continue;
		}
		if (ch === '\\') {
			if (i + 1 >= pattern.length) return;
			const next = pattern[i + 1];
			if (next === 'b' || next === 'B') return;
			atoms++;
			i++;
			continue;
		}
		if (ch === '+') {
			if (atoms === 0 || i !== pattern.length - 1) return;
			continue;
		}
		if ('()*?{}|^$'.includes(ch)) return;
		atoms++;
	}
	if (inClass || atoms === 0) return;
	try {
		return new RegExp(pattern, 'gu');
	} catch {
		return;
	}
}

function fields(value: unknown): Record<string, unknown> | undefined {
	if (typeof value !== 'object' || value === null || Array.isArray(value)) return undefined;
	return value as Record<string, unknown>;
}

async function replaceClipboard(
	convert: (text: string) => string | undefined,
): Promise<ActionEffect> {
	const clip = await clipboard.read();
	const text = clip?.type === 'url' ? clip.url : clip?.type === 'text' ? clip.text : undefined;
	if (!text || text.length > LIMIT || text.includes('\0'))
		return { type: 'toast', text: 'Copy text up to 8,192 UTF-16 units first.' };
	let result: string | undefined;
	try {
		result = convert(text);
	} catch (error) {
		return {
			type: 'toast',
			text: error instanceof RangeError ? 'Result too large.' : 'Invalid input.',
		};
	}
	if (!result) return { type: 'toast', text: 'No matches.' };
	if (result.length > LIMIT || result.includes('\0'))
		return { type: 'toast', text: 'Result too large or contains NUL.' };
	await clipboard.writeText(result);
	return { type: 'hide' };
}

export const actions = {
	async transform(data): Promise<ActionEffect> {
		const tool = fields(data)?.tool;
		const found = TOOLS.find(([name]) => name === tool);
		if (!found) return { type: 'toast', text: 'Choose a transformation again.' };
		return replaceClipboard(found[1]);
	},
	async extract(data): Promise<ActionEffect> {
		const pattern = fields(data)?.pattern;
		if (typeof pattern !== 'string')
			return { type: 'fieldErrors', errors: { pattern: PATTERN_ERROR } };
		const expression = compile(pattern);
		if (!expression) return { type: 'fieldErrors', errors: { pattern: PATTERN_ERROR } };
		return replaceClipboard((text) => text.match(expression)?.join('\n'));
	},
} satisfies Actions<Payloads>;
