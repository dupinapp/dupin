import { storage } from 'dupin';

const LOOKUP_MS = 1200;

export async function items() {
	await storage.usage().catch(() => {});
	return [
		{ id: 'one', title: 'Match entry one' },
		{ id: 'two', title: 'Match entry two' },
		{ id: 'other', title: 'Other entry' },
	];
}

export function search() {
	const until = Date.now() + LOOKUP_MS;
	while (Date.now() < until) {}
	return [
		{ id: 'one', title: 'Repeated entry' },
		{ id: 'computed', title: 'Computed entry' },
	];
}
