export async function search(query) {
	if (!query.trim()) return [];
	return [
		{
			id: 'null-copy',
			title: 'Null copy action',
			actions: [{ title: 'Copy', copy: undefined }],
		},
	];
}
