import type { Item, SearchContext } from 'dupin';

import { parse } from './parse.ts';
import {
	formatIso,
	formatOffset,
	LOCAL,
	LONDON,
	supports,
	TOKYO,
	UTC,
	wallClock,
} from './zones.ts';
import type { Zone } from './zones.ts';

const WEEKDAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];

function row(value: string, subtitle: string): Item {
	return { title: value, subtitle, actions: [{ title: 'Copy', copy: value }] };
}

function zoneRow(zone: Zone, instant: number): Item {
	if (!supports(zone, instant)) {
		return {
			title: `${zone.name} is not supported for this year`,
			subtitle: `${zone.firstYear} to ${zone.lastYear}`,
		};
	}
	const offset = zone.offsetAt(instant);
	const wall = wallClock(zone, instant);
	const suffix = zone === UTC ? 'Z' : formatOffset(offset);
	const weekday = WEEKDAYS[new Date(wall).getUTCDay()];
	const label = zone === UTC ? 'UTC' : `${zone.name}, UTC${formatOffset(offset)}`;
	return row(formatIso(wall, suffix), `${weekday} · ${label}`);
}

function rows(instant: number, target: Zone | undefined): Item[] {
	if (!supports(UTC, instant)) {
		return [{ title: 'Outside the years 0001 to 9999', subtitle: 'Choose a closer instant' }];
	}
	const zones = [...new Set([...(target ? [target] : []), UTC, LOCAL, LONDON, TOKYO])];
	const epoch = [
		row(String(Math.floor(instant / 1000)), 'Epoch seconds'),
		row(String(instant), 'Epoch milliseconds'),
	];
	const converted = zones.map((zone) => zoneRow(zone, instant));
	return target ? [converted[0]!, ...epoch, ...converted.slice(1)] : [...epoch, ...converted];
}

export function search(query: string, ctx: SearchContext): Item[] {
	const parsed = parse(query, Date.now());
	if ('problem' in parsed) return [{ title: parsed.problem, subtitle: parsed.hint }];

	const { instants, target, note } = parsed;
	return instants
		.flatMap((instant, index) => {
			const section = note ? `${index === 0 ? 'Earlier' : 'Later'}: ${note}` : undefined;
			return rows(instant, target).map((item) => (section ? { ...item, section } : item));
		})
		.slice(0, ctx.limit);
}
