import { exec, items as catalogue, DupinError } from 'dupin';
import type { CatalogueItem, Items, Actions } from 'dupin';

function web(value: unknown): string | undefined {
	if (
		typeof value !== 'string' ||
		value.length > 2048 ||
		/[^!-~]|[\\<>"`{}^|]|%(?![\da-f]{2})/i.test(value)
	)
		return undefined;
	const match = /^https?:\/\/([^:/?#]+)(?::(\d{1,5}))?(?:[/?#].*)?$/i.exec(value);
	if (!match || match[1].length > 253 || (match[2] && (+match[2] < 1 || +match[2] > 65535)))
		return undefined;
	const labels = match[1].split('.');
	return /^[a-z]/i.test(labels[labels.length - 1]) &&
		labels.every((label) => /^(?!xn--)[a-z\d](?:[a-z\d-]{0,61}[a-z\d])?$/i.test(label))
		? match[1]
		: undefined;
}

function label(value: unknown) {
	return typeof value === 'string'
		? Array.from(value.replace(/[\p{C}\s]+/gu, ' ').trim())
				.slice(0, 120)
				.join('')
		: '';
}

function id(value: unknown): value is string {
	return typeof value === 'string' && /^[1-9]\d{0,15}$/.test(value);
}

const browsers = [
	{ key: 'chrome', title: 'Chrome', list: 'chrome-tabs', focus: 'chrome-focus' },
	{ key: 'brave', title: 'Brave', list: 'brave-tabs', focus: 'brave-focus' },
];

type Payloads = {
	focus: { browser: string; window: string; tab: string; digest: string };
};

function chosen(value: unknown): Set<string> {
	const names = typeof value === 'string' ? value.toLowerCase().split(/[\s,]+/) : [];
	return new Set(names.filter((name) => browsers.some((browser) => browser.key === name)));
}

function digest(value: unknown): value is string {
	return typeof value === 'string' && /^[A-Za-z0-9+/]{43}=$/.test(value);
}

async function read(browser: (typeof browsers)[number]) {
	let tabs: unknown;
	try {
		const result = await exec.run(browser.list);
		if (result.code !== 0 || result.truncated || !result.stdout) return [];
		tabs = JSON.parse(result.stdout);
	} catch (error) {
		if (error instanceof DupinError || error instanceof SyntaxError) return [];
		throw error;
	}
	if (!Array.isArray(tabs)) return [];
	const rows = new Map<string, CatalogueItem>();
	let budget = 460000;
	for (const entry of tabs) {
		if (!Array.isArray(entry)) continue;
		const [mode, window, tab, name, url, fingerprint] = entry;
		const host = web(url);
		if (mode !== 'normal' || !id(window) || !id(tab) || !host || !digest(fingerprint)) continue;
		const key = browser.key + '-' + window + '-' + tab;
		if (rows.has(key)) continue;
		const title = label(name) || host;
		budget -= 512 + 4 * title.length + 2 * url.length;
		if (budget < 0) break;
		rows.set(key, {
			id: key,
			title,
			subtitle: url,
			matchText: browser.title + ' ' + url,
			accessories: [{ text: browser.title }],
			actions: [
				{
					title: 'Switch to Tab',
					run: 'focus',
					data: { browser: browser.key, window, tab, digest: fingerprint },
				},
			],
		});
		if (rows.size >= 250) break;
	}
	return [...rows.values()];
}

function payload(value: unknown): value is Payloads['focus'] {
	if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
	const fields = value as Record<string, unknown>;
	const { browser, window, tab, digest: fingerprint } = fields;
	return typeof browser === 'string' && id(window) && id(tab) && digest(fingerprint);
}

export const items: Items = async ({ preferences }) => {
	const enabled = chosen(preferences.browsers);
	const selected = browsers.filter((browser) => enabled.has(browser.key));
	if (!selected.length) {
		if (typeof preferences.browsers === 'string' && preferences.browsers.trim()) {
			return {
				items: [
					{ id: 'notice', title: 'Set Browsers to chrome, brave or "chrome, brave" in Settings' },
				],
				ttl: 5,
			};
		}
		return { items: [], ttl: 5 };
	}
	const lists = await Promise.all(selected.map(read));
	return { items: lists.flat(), ttl: 5 };
};

export const actions = {
	async focus(data, ctx) {
		if (payload(data)) {
			const browser = browsers.find((b) => b.key === data.browser);
			if (browser && chosen(ctx.preferences.browsers).has(browser.key)) {
				const result = await exec.run(browser.focus, {
					window: data.window,
					tab: data.tab,
					digest: data.digest,
				});
				if (result.code === 0 && !result.truncated && result.stdout?.trim() === 'focused')
					return { type: 'hide' };
			}
		}
		catalogue.invalidate();
		return { type: 'refresh', toast: 'Tab unavailable. Search again.' };
	},
} satisfies Actions<Payloads>;
