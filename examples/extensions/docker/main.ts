import { DupinError, exec, items as catalogue } from 'dupin';
import type { Action, Actions, CatalogueItem, ItemsResult } from 'dupin';

type Operation = 'start' | 'stop';
type Payloads = {
	start: { id: string };
	stop: { id: string };
};

const containerId = /^[a-f0-9]{64}$/;

export async function items(): Promise<ItemsResult> {
	let result;
	try {
		result = await exec.run('list');
	} catch (error) {
		if (error instanceof DupinError && ['denied', 'revoked', 'os-denied'].includes(error.code))
			return { ttl: 5, items: [{ id: 'denied', title: 'Docker listing was denied' }] };
		throw error;
	}
	if (result.code !== 0 || result.truncated || result.stdout === undefined)
		throw new Error('Cannot list local Docker containers');
	if (!result.stdout.trim())
		return { ttl: 5, items: [{ id: 'empty', title: 'No local Docker containers' }] };
	const items: CatalogueItem[] = [];
	for (const line of result.stdout.split('\n')) {
		const parts = line.split('|');
		if (parts.length !== 3) continue;
		const [id, name, state] = parts;
		if (
			!containerId.test(id) ||
			!name ||
			!state ||
			!/^[a-zA-Z0-9][a-zA-Z0-9_.-]{0,254}$/.test(name) ||
			!/^[a-z]{1,20}$/.test(state)
		)
			continue;
		const actions: Action<Payloads>[] = [{ title: 'Copy Container ID', copy: id }];
		if (state === 'running')
			actions.push({
				title: 'Stop Container',
				run: 'stop',
				data: { id },
				confirm: `Stop ${name} (${id.slice(0, 12)})?`,
			});
		if (state === 'created' || state === 'exited')
			actions.push({
				title: 'Start Container',
				run: 'start',
				data: { id },
				confirm: `Start ${name} (${id.slice(0, 12)})?`,
			});
		items.push({
			id,
			title: name,
			subtitle: `${state} · ${id.slice(0, 12)}`,
			keywords: [id],
			actions,
		});
		if (items.length === 500) break;
	}
	if (!items.length) throw new Error('Invalid Docker listing');
	return { ttl: 5, items };
}

function change(operation: Operation): Actions<Payloads>[Operation] {
	return async (data) => {
		const id = data?.id;
		if (typeof id !== 'string' || !containerId.test(id)) throw new Error('Invalid container ID');
		const result = await exec.run(operation, { id });
		catalogue.invalidate();
		return {
			type: 'toast',
			text:
				result.code === 0
					? operation === 'start'
						? 'Container started'
						: 'Container stopped'
					: `Could not confirm container ${operation}`,
		};
	};
}

export const actions = { start: change('start'), stop: change('stop') } satisfies Actions<Payloads>;
