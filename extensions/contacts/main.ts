import { contacts, DupinError } from 'dupin';
import type {
	Actions,
	CatalogueItem,
	CatalogueList,
	CatalogueUpdate,
	Contact,
	Item,
	ItemsContext,
	Section,
	Views,
} from 'dupin';

/**
 * Asked again this often while the keyword shows the list, so a contact added or changed in
 * Contacts shows up without Dupin holding the list for long.
 */
const TTL_SECONDS = 300;
/** The most contacts one read, and one part of the catalogue, holds. */
const PAGE = 500;
/**
 * Stop reading into a part past this much row text, below the 1 MiB a part may carry; one read
 * of contacts makes rows of at most about 768 KiB.
 */
const PART_TEXT_BYTES = 192 * 1024;
/** What a catalogue item's `keywords` hold. */
const MAX_KEYWORDS = 16;
const MAX_KEYWORD_BYTES = 64;

/** UTF-8 bytes, which the guest has no `TextEncoder` to count. */
const bytes = (text: string) => encodeURIComponent(text).replace(/%[0-9A-F]{2}/g, '.').length;

/** The organisation, addresses and numbers, so typing any of them finds the contact. */
function keywords(contact: Contact): string[] {
	const words = [
		contact.organization,
		...contact.emails.map((email) => email.address),
		...contact.phones.map((phone) => phone.number),
	];
	return words
		.filter((word): word is string => word !== null && bytes(word) <= MAX_KEYWORD_BYTES)
		.slice(0, MAX_KEYWORDS);
}

function row(contact: Contact): CatalogueItem {
	const subtitle = [contact.organization, contact.emails[0]?.address, contact.phones[0]?.number]
		.filter((part) => part)
		.join(' · ');
	return {
		id: contact.id,
		title: contact.name,
		...(subtitle ? { subtitle } : {}),
		keywords: keywords(contact),
		actions: [
			{
				title: 'Show Addresses and Numbers',
				run: 'show',
				data: { id: contact.id, name: contact.name },
			},
			{ title: 'Copy Name', copy: contact.name },
		],
	};
}

/**
 * Every contact, in the order Contacts lists them, a part at a time. Until macOS and you allow
 * reading them, the list is empty and Dupin lists the request to allow it, then reads it again.
 */
export async function items(ctx: ItemsContext): Promise<CatalogueList | CatalogueUpdate> {
	const offset = ctx.reason === 'more' ? Number(ctx.cursor ?? 0) : 0;
	try {
		// A read stops early at its own text budget, so a part takes as many reads as fit, and a
		// list of long contacts doesn't need more parts than Dupin takes.
		const rows: CatalogueItem[] = [];
		let text = 0;
		let next: number | null = offset;
		while (next !== null && rows.length < PAGE && text < PART_TEXT_BYTES) {
			const page = await contacts.list({ offset: next, limit: PAGE - rows.length });
			for (const contact of page.contacts) {
				const item = row(contact);
				rows.push(item);
				text += bytes(JSON.stringify(item));
			}
			next = page.next;
		}
		const more = next === null ? {} : { more: true, cursor: String(next) };
		// The first part replaces what Dupin holds; each further part adds to it.
		return offset === 0
			? { items: rows, ttl: TTL_SECONDS, ...more }
			: { type: 'update', append: rows, ttl: TTL_SECONDS, ...more };
	} catch (error) {
		if (error instanceof DupinError && error.code === 'needs-consent') return { items: [] };
		throw error;
	}
}

function matches(item: Item, query: string): boolean {
	const words = query.toLowerCase().split(/\s+/).filter(Boolean);
	const text = `${item.title} ${item.subtitle ?? ''}`.toLowerCase();
	return words.every((word) => text.includes(word));
}

function sections(contact: Contact): Section[] {
	const emails: Item[] = contact.emails.map((email, index) => ({
		id: `email-${index}`,
		title: email.address,
		subtitle: email.label ?? 'Email',
		icon: 'sf:envelope',
		url: email.url,
		text: email.address,
	}));
	const phones: Item[] = contact.phones.map((phone, index) => ({
		id: `phone-${index}`,
		title: phone.number,
		subtitle: phone.label ?? 'Phone',
		icon: 'sf:phone',
		url: phone.url,
		text: phone.number,
		actions: [{ title: 'FaceTime', open: phone.facetime }],
	}));
	const card: Item = {
		id: 'contact',
		title: 'Open in Contacts',
		subtitle: contact.name,
		icon: 'sf:person.crop.square',
		url: contact.link,
	};
	return [
		{ title: 'Email', items: emails },
		{ title: 'Phone', items: phones },
		{ title: 'Contacts', items: [card] },
	].filter((section) => section.items.length > 0);
}

export const actions: Actions = {
	/** Opens the contact's page, titled with its name. */
	show(data) {
		const { id, name } = data as { id: string; name: string };
		return { type: 'push', view: 'contact', title: name, state: { id } };
	},
};

export const views: Views = {
	/** A contact's addresses and numbers: Enter writes to or calls one, ⌘K shows the rest. */
	async contact(ctx) {
		const { id } = ctx.state as { id: string };
		const contact = await contacts.get(id);
		if (contact === null) {
			return { items: [], emptyText: 'This contact is no longer in Contacts' };
		}
		const shown = sections(contact)
			.map((section) => ({
				...section,
				items: section.items.filter((item) => matches(item, ctx.query)),
			}))
			.filter((section) => section.items.length > 0);
		return { sections: shown, emptyText: 'No address or number matches' };
	},
};
