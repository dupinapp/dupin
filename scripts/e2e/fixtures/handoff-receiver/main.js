export async function search() {
	return [{ title: 'Receiver ready' }];
}

export const views = {
	pushed: () => [{ title: 'Pushed by the receiver' }],
};

export const actions = {
	inspect(input) {
		if (input.url.endsWith('push')) return { type: 'push', view: 'pushed' };
		if (input.url.endsWith('slow')) {
			const end = Date.now() + 8000;
			let now = Date.now();
			while (now < end) now = Date.now();
		}
		return { type: 'toast', text: `Received ${JSON.stringify(input)}` };
	},
	quote(input) {
		return {
			type: 'toast',
			text: `Received ${Object.keys(input)} ${encodeURIComponent(input.text)}`,
		};
	},
};
