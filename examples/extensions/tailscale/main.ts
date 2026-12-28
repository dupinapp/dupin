import { exec } from 'dupin';
import type { Action, Actions, CatalogueItem, ItemsResult } from 'dupin';

function canConnect(ip: unknown): ip is string {
	if (typeof ip !== 'string' || !/^100(?:\.(?:0|[1-9]\d{0,2})){3}$/.test(ip)) return false;
	const [, subnet, third, fourth] = ip.split('.').map(Number);
	return subnet >= 64 && subnet < 128 && third < 256 && fourth < 256;
}

function dnsName(value: unknown): string | undefined {
	if (typeof value !== 'string') return;
	const name = value.replace(/\.$/, '');
	if (
		name.length <= 128 &&
		name.split('.').every((label) => /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/i.test(label))
	)
		return name;
}

export async function items(): Promise<ItemsResult> {
	const result = await exec.run('devices');
	if (result.code !== 0 || result.truncated || !result.stdout)
		throw new Error('Cannot read Tailscale status');
	let status;
	try {
		status = JSON.parse(result.stdout);
	} catch {
		throw new Error('Invalid Tailscale report');
	}
	const devices = new Map<string, CatalogueItem>();
	const online = new Set<string>();
	for (const peer of Object.values<unknown>(status?.Peer ?? {})) {
		if (!peer || typeof peer !== 'object') continue;
		const ip =
			'TailscaleIPs' in peer && Array.isArray(peer.TailscaleIPs)
				? peer.TailscaleIPs.find(canConnect)
				: undefined;
		const name = 'DNSName' in peer ? dnsName(peer.DNSName) : undefined;
		const title = name ?? ip;
		if (!title) continue;
		const id = ip ?? title.toLowerCase();
		const reachable = 'Online' in peer ? peer.Online : undefined;
		if (reachable === true) online.add(id);
		const state =
			typeof reachable === 'boolean' ? (reachable ? 'Online' : 'Offline') : 'Unknown status';
		const actions: Action[] = [];
		if (name) actions.push({ title: 'Copy SSH Target', copy: name });
		if (ip)
			actions.push(
				{ title: 'Copy Tailscale IP', copy: ip },
				{
					title: 'Connect via SSH',
					run: 'connect',
					data: ip,
					confirm: `Open ssh://${ip} with your SSH handler?`,
				},
			);
		devices.set(id, {
			id,
			title,
			subtitle: ip && name ? `${state} · ${ip}` : state,
			keywords: ip ? [ip] : [],
			actions,
		});
	}
	const sorted = [...devices.values()].sort(
		(a, b) => Number(online.has(b.id)) - Number(online.has(a.id)),
	);
	return { ttl: 30, items: sorted.slice(0, 500) };
}

export const actions: Actions = {
	async connect(target) {
		if (typeof target !== 'string' || !canConnect(target)) throw new Error('Invalid SSH target');
		const result = await exec.run('connect', { target });
		return { type: 'toast', text: result.code === 0 ? 'Opened SSH URL' : 'Could not open SSH URL' };
	},
};
