export function search(query, { preferences }) {
	return [{ title: `Project: ${preferences.project || 'not set'}`, subtitle: query }];
}
