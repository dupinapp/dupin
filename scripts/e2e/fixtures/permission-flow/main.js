import { context, storage } from 'dupin';

export async function search(query) {
	if (!query.trim()) return [];
	await storage.usage();
	await context.frontmost();
	return [{ id: 'ready', title: 'Permissions Ready' }];
}
