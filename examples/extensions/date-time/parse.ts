import { DAY, instantsAt, supports, utcMillis, wallClock, ZONES, LOCAL } from './zones.ts';
import type { Zone } from './zones.ts';

export type Parsed =
	| { instants: number[]; target?: Zone; note?: string }
	| { problem: string; hint: string };

const WEEKDAYS = ['sunday', 'monday', 'tuesday', 'wednesday', 'thursday', 'friday', 'saturday'];
const EXAMPLES = 'Try next friday 3pm, 1700000000 or 2026-03-29T12:00Z to tokyo';

const ISO =
	/^(\d{4})-(\d{2})-(\d{2})[t ](\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,3}))?)? ?(z|[+-]\d{2}:?\d{2})?$/;
const DATE = `today|tomorrow|yesterday|(?:(?:next|last|this) )?(?:${WEEKDAYS.join('|')})|\\d{4}-\\d{2}-\\d{2}`;
const TIME =
	'noon|midnight|\\d{1,2}(?::\\d{2}(?::\\d{2})?)? ?(?:am|pm)|\\d{1,2}:\\d{2}(?::\\d{2})?';
const NATURAL = new RegExp(`^(${DATE})?(?:(?:^| )(?:at )?(${TIME}))?$`);
const EPOCH = /^(-?\d+) ?(s|ms)?$/;

function fail(problem: string, hint = EXAMPLES): Parsed {
	return { problem, hint };
}

function zoneNamed(name: string): Zone | undefined {
	return Object.prototype.hasOwnProperty.call(ZONES, name) ? ZONES[name] : undefined;
}

function calendarDay(year: number, month: number, day: number): number | undefined {
	const millis = utcMillis(year, month, day);
	const date = new Date(millis);
	const same = date.getUTCMonth() === month - 1 && date.getUTCDate() === day;
	return year >= 1 && same ? millis : undefined;
}

function relativeDay(words: string, today: number): number | undefined {
	if (words === 'today') return today;
	if (words === 'tomorrow') return today + DAY;
	if (words === 'yesterday') return today - DAY;
	const numeric = /^(\d{4})-(\d{2})-(\d{2})$/.exec(words);
	if (numeric) return calendarDay(Number(numeric[1]), Number(numeric[2]), Number(numeric[3]));

	const parts = words.split(' ');
	const weekday = WEEKDAYS.indexOf(parts[parts.length - 1]!);
	const which = parts.length === 2 ? parts[0] : 'this';
	const ahead = (weekday - new Date(today).getUTCDay() + 7) % 7;
	if (which === 'last') return today - (7 - ahead) * DAY;
	return today + (which === 'next' && ahead === 0 ? 7 : ahead) * DAY;
}

function timeOfDay(words: string): number | undefined {
	if (words === 'noon') return 12 * 3_600_000;
	if (words === 'midnight') return 0;
	const match = /^(\d{1,2})(?::(\d{2})(?::(\d{2}))?)? ?(am|pm)?$/.exec(words)!;
	let hour = Number(match[1]);
	const minute = Number(match[2] ?? 0);
	const second = Number(match[3] ?? 0);
	const half = match[4];
	if (half) {
		if (hour < 1 || hour > 12) return undefined;
		hour = (hour % 12) + (half === 'pm' ? 12 : 0);
	}
	if (hour > 23 || minute > 59 || second > 59) return undefined;
	return ((hour * 60 + minute) * 60 + second) * 1000;
}

function offsetMinutes(text: string): number | undefined {
	if (text === 'z') return 0;
	const digits = text.slice(1).replace(':', '');
	const hours = Number(digits.slice(0, 2));
	const minutes = Number(digits.slice(2));
	if (hours > 23 || minutes > 59) return undefined;
	return (text.startsWith('-') ? -1 : 1) * (hours * 60 + minutes);
}

function fromWall(zone: Zone, wall: number, target: Zone | undefined): Parsed {
	if (!supports(zone, wall)) {
		return fail(
			`${zone.name} is supported from ${zone.firstYear} to ${zone.lastYear}`,
			'Add an offset such as +09:00 to give an exact instant',
		);
	}
	const instants = instantsAt(zone, wall);
	if (instants.length === 0) {
		return fail(
			`That time does not exist in ${zone.name}`,
			'The clocks skip over it; choose another time',
		);
	}
	const note = instants.length > 1 ? `happens twice in ${zone.name}` : undefined;
	return { instants, target, note };
}

export function parse(query: string, now: number): Parsed {
	let text = query.trim().toLowerCase().replace(/\s+/g, ' ');

	let target: Zone | undefined;
	const to = /(?:^| )to (\S+)$/.exec(text);
	if (to) {
		target = zoneNamed(to[1]!);
		if (!target) return fail(`Unknown time zone: ${to[1]}`, 'Use utc, local, london or tokyo');
		text = text.slice(0, to.index);
	}

	const words = text.split(' ');
	const source = zoneNamed(words[words.length - 1]!);
	if (source) {
		text = words.slice(0, -1).join(' ');
	}
	const zone = source ?? LOCAL;
	const conflict = () =>
		fail('That is already an exact instant', 'Write “to london” to convert it into a zone');

	if (text === '' || text === 'now') {
		if (source && target && source !== target)
			return fail('The current time takes one zone', 'Write “tokyo” or “to tokyo”');
		return { instants: [now], target: target ?? source };
	}

	const epoch = EPOCH.exec(text);
	if (epoch) {
		if (source) return conflict();
		const digits = epoch[1]!.replace('-', '').length;
		const unit =
			epoch[2] ?? (digits >= 9 && digits <= 11 ? 's' : digits >= 12 && digits <= 14 ? 'ms' : '');
		if (unit === '') return fail('Seconds or milliseconds?', 'End the number with s or ms');
		return { instants: [Number(epoch[1]) * (unit === 's' ? 1000 : 1)], target };
	}

	const iso = ISO.exec(text);
	if (iso) {
		const [, year, month, day, hour, minute, second = '0', fraction = '', suffix] = iso;
		const date = calendarDay(Number(year), Number(month), Number(day));
		const time = timeOfDay(`${hour}:${minute}:${second.padStart(2, '0')}`);
		if (date === undefined || time === undefined) return fail('That date or time is not valid');
		const wall = date + time + Number(fraction.padEnd(3, '0'));
		if (suffix === undefined) return fromWall(zone, wall, target);
		const offset = offsetMinutes(suffix);
		if (offset === undefined) return fail('That offset is not valid');
		if (source) return conflict();
		return { instants: [wall - offset * 60_000], target };
	}

	const natural = NATURAL.exec(text);
	if (!natural) return fail('Not a date or time this example reads');
	if (!supports(zone, wallClock(zone, now)))
		return fail(`${zone.name} does not support the current year`);
	const today = Math.floor(wallClock(zone, now) / DAY) * DAY;
	const date = natural[1] === undefined ? today : relativeDay(natural[1], today);
	const time = natural[2] === undefined ? 0 : timeOfDay(natural[2]);
	if (date === undefined || time === undefined) return fail('That date or time is not valid');
	return fromWall(zone, date + time, target);
}
