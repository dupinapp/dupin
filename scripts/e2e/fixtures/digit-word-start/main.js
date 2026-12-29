const rows = [
	{ id: 'compass', title: 'Compass' },
	{
		id: 'passphrase',
		title: 'Passphrase',
		actions: [{ title: 'Copy', copy: 'dupin-e2e-passphrase' }],
	},
	{ id: '1password', title: '1Password' },
];

export function items() {
	return { items: rows };
}
