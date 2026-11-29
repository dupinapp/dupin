import { DupinError, reminders } from 'dupin';
import type {
	Accessory,
	Action,
	Actions,
	Item,
	List,
	Reminder,
	SearchContext,
	Section,
} from 'dupin';

const MAX_ROWS = 50;
const MAX_ID_BYTES = 128;
/** The longest query the reminders service matches. */
const MAX_QUERY_CHARS = 200;

const OVERDUE = 'Overdue';
const TODAY = 'Today';
const UPCOMING = 'Upcoming';
const UNDATED = 'No Due Date';

const PRIORITY: Record<NonNullable<Reminder['priority']>, string> = {
	high: 'High',
	medium: 'Medium',
	low: 'Low',
};

/** The local day `time` falls on, counted from the epoch. */
function dayOf(time: number): number {
	const date = new Date(time);
	return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / 864e5;
}

/** Overdue, due today, due later or not due at all, as Reminders' own lists split them. */
function heading(reminder: Reminder, now: number): string {
	if (reminder.due === null) return UNDATED;
	const at = Date.parse(reminder.due.at);
	const day = dayOf(at);
	const today = dayOf(now);
	// A reminder due on a day isn't late until that day is over.
	if (reminder.due.allDay ? day < today : at < now) return OVERDUE;
	return day === today ? TODAY : UPCOMING;
}

function row(reminder: Reminder, section: string): Item {
	const title = reminder.title.trim();
	const { due } = reminder;
	const when = due === null ? null : section === TODAY ? due.labels.time : due.labels.date;
	const actions: Action[] = [{ title: 'Complete', run: 'complete', data: { id: reminder.id } }];
	if (reminder.link !== null) actions.push({ title: 'Open in Reminders', open: reminder.link });
	if (title !== '') actions.push({ title: 'Copy Title', copy: reminder.title });
	const accessories: Accessory[] = [];
	if (reminder.priority !== null) accessories.push({ tag: PRIORITY[reminder.priority] });
	const item: Item = {
		title: title === '' ? 'Untitled reminder' : reminder.title,
		subtitle: when === null ? reminder.list.name : `${when} · ${reminder.list.name}`,
		accessories,
		actions,
	};
	if (reminder.id.length <= MAX_ID_BYTES) item.id = reminder.id;
	return item;
}

/** The reminders not yet completed, overdue and due today first, as the service orders them. */
export async function search(query: string, ctx: SearchContext): Promise<List> {
	let listed: Reminder[];
	try {
		listed = await reminders.list({
			query: Array.from(query.trim()).slice(0, MAX_QUERY_CHARS).join(''),
			limit: Math.min(ctx.limit, MAX_ROWS),
		});
	} catch (error) {
		// Dupin lists the request to allow, or for macOS access, above the results.
		if (error instanceof DupinError && error.code === 'needs-consent') return { sections: [] };
		throw error;
	}
	const now = Date.now();
	const sections: Section[] = [OVERDUE, TODAY, UPCOMING, UNDATED].map((title) => ({
		title,
		items: [],
	}));
	for (const reminder of listed) {
		const title = heading(reminder, now);
		sections.find((section) => section.title === title)?.items.push(row(reminder, title));
	}
	return { sections: sections.filter((section) => section.items.length > 0) };
}

export const actions: Actions = {
	async complete(data) {
		const { id } = data as { id: string };
		const completed = await reminders.complete(id);
		if (completed === null) return { type: 'refresh', toast: 'That reminder is no longer there' };
		const title = completed.title.trim() === '' ? 'Untitled reminder' : completed.title;
		return { type: 'refresh', toast: `Completed “${title}”` };
	},
};
