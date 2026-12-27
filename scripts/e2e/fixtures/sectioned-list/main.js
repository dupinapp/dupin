export async function search(query) {
	if (query.trim().endsWith('windowed')) {
		return Array.from({ length: 50 }, (_, index) => ({
			id: `windowed-${index + 1}`,
			title: `Windowed row ${index + 1}`,
			detail: { markdown: `Preview for row ${index + 1}.` },
		}));
	}
	return {
		sections: [
			{
				title: 'One long section',
				items: Array.from({ length: 24 }, (_, index) => ({
					id: `row-${index + 1}`,
					title: `Section row ${index + 1}`,
				})),
			},
		],
	};
}
