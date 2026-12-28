import type { CatalogueItem } from 'dupin';

export function items(): CatalogueItem[] {
	return [
		{ id: 'ellipsis', title: 'Ellipsis', text: '…' },
		{ id: 'arrow', title: 'Right arrow', text: '→' },
	];
}
