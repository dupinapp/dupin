import { storage } from 'dupin';

export async function search(query) {
	if (query.trim() === 'save') {
		await storage.put({ saved: true });
		return [{ title: 'Record saved' }];
	}
	const { records } = await storage.list();
	if (records.length === 0) return [{ title: 'No records found' }];
	return [{ title: records.length === 1 ? '1 record found' : `${records.length} records found` }];
}
