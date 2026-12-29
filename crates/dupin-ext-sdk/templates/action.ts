import type { Actions, Item } from 'dupin';

export function search(query: string): Item[] {
	const text = query.trim();
	if (!text) return [];

	const words = text.split(/\s+/).length;
	return [{ title: 'Count words', actions: [{ title: 'Count', run: 'count', data: words }] }];
}

export const actions = {
	count(words) {
		if (typeof words !== 'number') return;
		return { type: 'toast', text: words === 1 ? '1 word' : `${words} words` };
	},
} satisfies Actions;
