const TEXTS = {
	text: 'alpha\nbeta\u202Egamma\u200B\u00A0 ',
	long: `${'x'.repeat(300)}QQMIDDLE${'x'.repeat(292)}QQTAIL`,
};

export async function search(query) {
	const term = query.trim();
	if (term in TEXTS) {
		return [{ title: 'Handoff text', actions: [{ title: 'Copy text', copy: TEXTS[term] }] }];
	}
	const url = `https://example.org/handoff?item=${term}`;
	return [{ title: 'Handoff sample', actions: [{ title: 'Open sample', open: url }] }];
}
