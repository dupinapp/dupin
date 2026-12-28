import { exec, files } from 'dupin';
import type { Action, Actions, ItemsResult } from 'dupin';

function canConnect(name: string): boolean {
	return /^[a-z][a-z0-9-]{0,62}$/i.test(name) && !name.endsWith('-');
}

export async function items(): Promise<ItemsResult> {
	const config = await files.read('config', '');
	if (config.truncated) throw new Error('SSH config exceeds 256 KiB');
	const aliases = new Map<string, string>();
	for (const line of config.text.split(/\r?\n/)) {
		const hosts = /^\s*Host(?:\s*=\s*|\s+)([^#]+)/i.exec(line)?.[1];
		if (!hosts || /["'\\]/.test(hosts)) continue;
		for (const name of hosts.trim().split(/\s+/)) {
			if (!/^[a-z0-9][a-z0-9._-]{0,127}$/i.test(name)) continue;
			const id = name.toLowerCase();
			if (!aliases.has(id)) aliases.set(id, name);
		}
	}
	return {
		ttl: 60,
		items: [...aliases].slice(0, 500).map(([id, title]) => {
			const actions: Action[] = [{ title: 'Copy SSH Target', copy: title }];
			if (canConnect(title))
				actions.push({
					title: 'Connect via SSH',
					run: 'connect',
					data: title,
					confirm: `Open ssh://${title} with your SSH handler?`,
				});
			return { id, title, actions };
		}),
	};
}

export const actions: Actions = {
	async connect(target) {
		if (typeof target !== 'string' || !canConnect(target)) throw new Error('Invalid SSH target');
		const result = await exec.run('connect', { target });
		return { type: 'toast', text: result.code === 0 ? 'Opened SSH URL' : 'Could not open SSH URL' };
	},
};
