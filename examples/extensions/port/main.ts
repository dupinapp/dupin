import { DupinError, exec, items as catalogue } from 'dupin';
import type { Action, Actions, CatalogueItem, ItemsResult } from 'dupin';

const TTL_SECONDS = 2;
const MAX_ROWS_PER_ANSWER = 500;
const LSOF_NONE_FOUND = 1;
const LSOF_NAME_LIMIT = 31;
const CONNECTED = '->';

interface Listener {
	protocol: 'TCP' | 'UDP';
	port: number;
	pid: number;
	command: string;
	addresses: string[];
}

interface Target {
	pid: number;
	name: string;
}

function endpoint(name: string): { address: string; port: number } | null {
	if (name.includes(CONNECTED)) return null;
	const colon = name.lastIndexOf(':');
	const digits = name.slice(colon + 1);
	if (!/^[0-9]{1,5}$/.test(digits) || /[\p{Cc}\p{Cf}]/u.test(name)) return null;
	const port = Number(digits);
	if (colon <= 0 || !Number.isInteger(port) || port <= 0 || port > 65535) return null;
	return { address: name.slice(0, colon), port };
}

export function parseListeners(stdout: string): Listener[] {
	const listeners = new Map<string, Listener>();
	let pid = 0;
	let command = '';
	let protocol = '';
	for (const line of stdout.split('\n')) {
		const field = line[0];
		const value = line.slice(1);
		if (field === 'p') {
			pid = /^[1-9]\d{0,8}$/.test(value) ? Number(value) : 0;
			command = protocol = '';
		} else if (field === 'c') command = value;
		else if (field === 'f') protocol = '';
		else if (field === 'P') protocol = value;
		else if (field === 'n' && (protocol === 'TCP' || protocol === 'UDP')) {
			const found = endpoint(value);
			if (!found || !pid || !command || /[\p{Cc}\p{Cf}]/u.test(command)) continue;
			const key = `${protocol}-${found.port}-${pid}`;
			const listener = listeners.get(key) ?? {
				protocol,
				port: found.port,
				pid,
				command,
				addresses: [],
			};
			if (!listener.addresses.includes(found.address)) listener.addresses.push(found.address);
			listeners.set(key, listener);
		}
	}
	return [...listeners.values()].sort(
		(a, b) => a.port - b.port || a.protocol.localeCompare(b.protocol) || a.pid - b.pid,
	);
}

function local(listener: Listener): boolean {
	return listener.addresses.some((address) =>
		['*', '0.0.0.0', '[::]', '127.0.0.1', '[::1]'].includes(address),
	);
}

async function projects(listeners: Listener[]): Promise<Map<number, string>> {
	const names = new Map<number, string>();
	const pids = [...new Set(listeners.filter(local).map((listener) => listener.pid))].slice(0, 100);
	if (!pids.length) return names;
	try {
		const result = await exec.run('directories', { pids: pids.join(',') });
		if (result.code !== 0 || result.truncated) return names;
		let pid = 0;
		for (const field of (result.stdout ?? '').split('\0')) {
			const value = field.replace(/^\n/, '');
			if (value.startsWith('p')) pid = Number(value.slice(1));
			if (!pids.includes(pid) || !value.startsWith('n/') || /[\p{Cc}\p{Cf}]/u.test(value)) continue;
			const name = value.split('/').at(-1);
			if (name && name.trim() && encodeURIComponent(name).replace(/%../g, 'x').length <= 64)
				names.set(pid, name);
		}
	} catch (error) {
		if (!(error instanceof DupinError)) throw error;
	}
	return names;
}

function row(listener: Listener, read: number, project?: string): CatalogueItem {
	const { protocol, port, pid, command } = listener;
	const target: Target = { pid, name: command };
	const actions: Action[] = [];
	const isLocal = local(listener);
	const host = isLocal ? 'localhost' : listener.addresses[0];
	if (protocol === 'TCP' && isLocal)
		actions.push({ title: 'Open in Browser', open: `http://localhost:${port}` });
	actions.push(
		{ title: 'Copy Address', copy: `${host}:${port}` },
		{ title: 'Copy Port', copy: String(port) },
		{
			title: 'Terminate',
			run: 'terminate',
			data: { ...target },
			confirm: `Terminate ${command}, which listens on ${port}?`,
		},
	);
	return {
		id: `${protocol}-${port}-${pid}`,
		title: String(port),
		subtitle: `${project ? project + ' · ' : ''}${command} · ${pid} · ${listener.addresses.join(', ')}`,
		keywords: [
			...new Set([
				command,
				String(pid),
				...(project ? [project] : []),
				...(isLocal ? ['localhost'] : []),
			]),
		].filter((word) => encodeURIComponent(word).replace(/%../g, 'x').length <= 64),
		accessories: [{ tag: protocol }, { freshness: read }],
		actions,
	};
}

function runs(program: string, listed: string): boolean {
	return program === listed || (listed.length === LSOF_NAME_LIMIT && program.startsWith(listed));
}

export async function items(): Promise<ItemsResult> {
	const listed = await exec.run('sockets');
	const read = Date.now();
	if (listed.code !== 0 && listed.code !== LSOF_NONE_FOUND)
		throw new Error(`lsof exited ${listed.code ?? 'on a signal'}`);
	const output = listed.stdout ?? '';
	const complete = listed.truncated ? output.slice(0, output.lastIndexOf('\n') + 1) : output;
	const listeners = parseListeners(complete).slice(0, MAX_ROWS_PER_ANSWER);
	const names = await projects(listeners);
	const rows = listeners.map((listener) => row(listener, read, names.get(listener.pid)));
	return { items: rows, ttl: TTL_SECONDS };
}

export const actions: Actions = {
	async terminate(data) {
		const { pid, name } = data as unknown as Target;
		if (!Number.isInteger(pid) || pid <= 1)
			return { type: 'toast', text: `Dupin doesn't signal ${name}` };
		const identified = await exec.run('identify', { pid: String(pid) });
		const path = (identified.stdout ?? '').trim();
		const program = path.slice(path.lastIndexOf('/') + 1);
		if (identified.code !== 0) return { type: 'toast', text: `${name} (${pid}) has already ended` };
		if (program.toLowerCase() === 'dupin' || path.includes('/Dupin.app/')) {
			return { type: 'toast', text: "Dupin doesn't quit itself" };
		}
		if (identified.truncated || !runs(program, name)) {
			return {
				type: 'toast',
				text: `PID ${pid} now belongs to another program, so Dupin left it alone`,
			};
		}
		const sent = await exec.run('terminate', { pid: String(pid) });
		catalogue.invalidate();
		return {
			type: 'toast',
			text:
				sent.code === 0
					? `Asked ${name} (${pid}) to quit`
					: `Couldn't signal ${name} (${pid}): it isn't yours, or it ended`,
		};
	},
};
