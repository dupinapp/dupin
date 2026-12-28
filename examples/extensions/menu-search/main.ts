import { DupinError, windows } from 'dupin';
import type { Actions, Item, SearchContext } from 'dupin';

export async function search(query: string, ctx: SearchContext): Promise<Item[]> {
	const words = query.trim().toLowerCase().split(/\s+/);
	try {
		const { choices, truncated } = await windows.menu();
		const rows: Item[] = choices
			.filter(({ title, subtitle }) => {
				const label = `${title} ${subtitle}`.toLowerCase();
				return words.every((word) => label.includes(word));
			})
			.slice(0, truncated ? ctx.limit - 1 : ctx.limit)
			.map(({ id, title, subtitle }) => ({
				title,
				subtitle,
				actions: [{ title: 'Run Command', run: 'press', data: id }],
			}));
		if (truncated)
			rows.push({
				title: 'Some menu commands are missing',
				subtitle: 'This app has more commands than Dupin can read at once.',
			});
		return rows;
	} catch (error) {
		if (error instanceof DupinError && error.code === 'needs-consent') return [];
		throw error;
	}
}

export const actions = {
	async press(data) {
		if (typeof data !== 'string') return;
		try {
			await windows.press(data);
			return { type: 'hide' };
		} catch (error) {
			if (!(error instanceof DupinError)) throw error;
			if (error.code === 'needs-consent') return;
			return { type: 'toast', text: error.message };
		}
	},
} satisfies Actions;
