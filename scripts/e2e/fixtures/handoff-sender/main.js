export async function search(query) {
	return [
		{
			title: 'Handoff sample',
			actions: [{ title: 'Open sample', open: `https://example.org/handoff?item=${query.trim()}` }],
		},
	];
}
