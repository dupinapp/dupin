import { exec } from 'dupin';
import type { Action, Actions, Search } from 'dupin';

type Payloads = {
	choose: { url: string };
	open: { profile: string; url: string };
};

function hostname(value: string): string | undefined {
	if (value.length > 2048 || /[^!-~]|[\\<>"`{}^|]|%(?![\da-f]{2})/i.test(value)) return undefined;
	const match = /^https?:\/\/([^:/?#]+)(?::(\d{1,5}))?(?:[/?#].*)?$/i.exec(value);
	if (!match || match[1].length > 253 || (match[2] && (+match[2] < 1 || +match[2] > 65535)))
		return undefined;
	const labels = match[1].split('.');
	return /^[a-z]/i.test(labels[labels.length - 1]) &&
		labels.every((label) => /^(?!xn--)[a-z\d](?:[a-z\d-]{0,61}[a-z\d])?$/i.test(label))
		? match[1].toLowerCase()
		: undefined;
}

function web(value: unknown): value is string {
	return typeof value === 'string' && hostname(value) !== undefined;
}

const routes = [
	{ profile: 'safari', title: 'Safari' },
	{ profile: 'chrome', title: 'Chrome · Default' },
	{ profile: 'chrome-one', title: 'Chrome · Profile 1' },
];

function destinations(host: string, rules: unknown) {
	if (typeof rules === 'string') {
		for (const rule of rules.split(',')) {
			const [domain, profile, extra] = rule.split('=').map((part) => part.trim());
			if (domain.toLowerCase() !== host || extra !== undefined) continue;
			const first = routes.find((route) => route.profile === profile);
			if (first) return [first, ...routes.filter((route) => route !== first)];
		}
	}
	return routes;
}

export const search: Search = (query, ctx) => {
	const url = query.trim();
	const host = hostname(url);
	if (!host) return [];
	return destinations(host, ctx.preferences.routes).map(({ profile, title }) => ({
		title,
		subtitle: url,
		actions: [
			{ title: 'Open in ' + title, run: 'open', data: { profile, url } },
		] satisfies Action<Payloads>[],
	}));
};

export const actions = {
	choose(data) {
		const url = data?.url;
		if (typeof url === 'string' && web(url)) {
			if (url.length <= 1024) return { type: 'enter', command: 'url-router', query: url };
			return {
				type: 'toast',
				text: 'Open this link with Return instead. URL Router handoffs take up to 1,024 bytes.',
			};
		}
		return { type: 'toast', text: 'Choose an HTTP or HTTPS address up to 1,024 bytes.' };
	},
	async open(data) {
		const url = data?.url;
		const profile = data?.profile;
		if (typeof url === 'string' && typeof profile === 'string' && web(url)) {
			const route = routes.find((route) => route.profile === profile);
			if (route && (await exec.run(route.profile, { url })).code === 0) return { type: 'hide' };
		}
		return { type: 'toast', text: 'Could not open this address' };
	},
} satisfies Actions<Payloads>;
