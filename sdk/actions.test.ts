import type { Action, Actions, ItemAction } from 'dupin';

type Payloads = { save: { text: string }; remove: { id: number }; refresh: null };

const actions = {
	save(data, ctx) {
		return { type: 'toast', text: data.text + ctx.query };
	},
	async remove(data) {
		return { type: 'toast', text: String(data.id) };
	},
	refresh() {},
} satisfies Actions<Payloads>;

const rows = [
	{ title: 'Save', run: 'save', data: { text: 'note' } },
	{ title: 'Refresh', run: 'refresh' },
	{ title: 'Copy', copy: 'note' },
] satisfies Action<Payloads>[];

type Accept<T extends true> = T;
type Reject<T extends false> = T;
type CanRun<T> = T extends Action<Payloads> ? true : false;

export type Checks = [
	Accept<(typeof rows)[number] extends Action ? true : false>,
	Accept<ItemAction extends Action ? true : false>,
	Accept<null extends Parameters<Actions[string]>[0] ? true : false>,
	Reject<CanRun<{ title: string; run: 'save' }>>,
	Reject<CanRun<{ title: string; run: 'save'; data: { id: number } }>>,
	Reject<CanRun<{ title: string; run: 'missing'; data: null }>>,
	Reject<typeof actions.remove extends Actions<Payloads>['save'] ? true : false>,
	Reject<Omit<typeof actions, 'save'> extends Actions<Payloads> ? true : false>,
];
