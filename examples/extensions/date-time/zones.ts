export interface Zone {
	name: string;
	firstYear: number;
	lastYear: number;
	offsetAt: (instant: number) => number;
}

const MINUTE = 60_000;
export const DAY = 86_400_000;

export function utcMillis(year: number, month: number, day: number): number {
	const date = new Date(0);
	date.setUTCFullYear(year, month - 1, day);
	return date.getTime();
}

function lastSundayAtOne(year: number, month: number): number {
	const end = utcMillis(year, month, 31);
	return end - new Date(end).getUTCDay() * DAY + 60 * MINUTE;
}

function londonOffset(instant: number): number {
	const year = new Date(instant).getUTCFullYear();
	const summer = instant >= lastSundayAtOne(year, 3) && instant < lastSundayAtOne(year, 10);
	return summer ? 60 : 0;
}

export const UTC: Zone = { name: 'UTC', firstYear: 1, lastYear: 9999, offsetAt: () => 0 };
export const LOCAL: Zone = {
	name: 'Local',
	firstYear: 1970,
	lastYear: 2099,
	offsetAt: (instant) => -new Date(instant).getTimezoneOffset(),
};
export const LONDON: Zone = {
	name: 'London',
	firstYear: 1996,
	lastYear: 2099,
	offsetAt: londonOffset,
};
export const TOKYO: Zone = { name: 'Tokyo', firstYear: 1996, lastYear: 2099, offsetAt: () => 540 };

export const ZONES: Record<string, Zone> = {
	utc: UTC,
	local: LOCAL,
	london: LONDON,
	'europe/london': LONDON,
	tokyo: TOKYO,
	'asia/tokyo': TOKYO,
};

export function supports(zone: Zone, instant: number): boolean {
	const year = new Date(instant).getUTCFullYear();
	return year >= zone.firstYear && year <= zone.lastYear;
}

export function wallClock(zone: Zone, instant: number): number {
	return instant + zone.offsetAt(instant) * MINUTE;
}

export function instantsAt(zone: Zone, wall: number): number[] {
	const offsets = new Set([zone.offsetAt(wall - DAY), zone.offsetAt(wall + DAY)]);
	return [...offsets]
		.map((offset) => wall - offset * MINUTE)
		.filter((instant) => wallClock(zone, instant) === wall)
		.sort((a, b) => a - b);
}

function pad(value: number, width = 2): string {
	return String(value).padStart(width, '0');
}

export function formatOffset(minutes: number): string {
	const size = Math.abs(minutes);
	return `${minutes < 0 ? '-' : '+'}${pad(Math.floor(size / 60))}:${pad(size % 60)}`;
}

export function formatIso(wall: number, suffix: string): string {
	const date = new Date(wall);
	const millis = date.getUTCMilliseconds();
	const day = `${pad(date.getUTCFullYear(), 4)}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())}`;
	const time = `${pad(date.getUTCHours())}:${pad(date.getUTCMinutes())}:${pad(date.getUTCSeconds())}`;
	return `${day}T${time}${millis === 0 ? '' : `.${pad(millis, 3)}`}${suffix}`;
}
