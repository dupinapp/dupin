export async function search() {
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
