import { DupinError, exec } from 'dupin';
import type { CatalogueItem, ItemsResult } from 'dupin';

function notice(title: string): ItemsResult {
	return { ttl: 10, items: [{ id: 'status', title }] };
}

function validDate(date: unknown): date is string {
	if (typeof date !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(date)) return false;
	const day = new Date(date + 'T00:00:00Z');
	return Number.isFinite(day.getTime()) && day.toISOString().slice(0, 10) === date;
}

function costLabel(cost: unknown, models: unknown): string {
	if (typeof cost !== 'number' || !Number.isFinite(cost) || cost < 0) return 'Cost unavailable';
	if (Array.isArray(models) && models.some((model) => model?.missingPricing === true))
		return 'Incomplete pricing';
	return cost > 0 && cost < 0.01 ? '<$0.01' : `$${cost.toFixed(2)}`;
}

export async function items(): Promise<ItemsResult> {
	let result;
	try {
		result = await exec.run('daily');
	} catch (error) {
		if (error instanceof DupinError && ['denied', 'revoked', 'os-denied'].includes(error.code))
			return notice('Access to ccusage was denied');
		throw error;
	}
	if (result.code !== 0) return notice('ccusage could not produce a daily report');
	if (result.truncated) return notice('The ccusage report exceeded the output limit');
	if (!result.stdout?.trim()) return notice('ccusage returned no report');
	let daily;
	try {
		daily = JSON.parse(result.stdout)?.daily;
	} catch {
		return notice('Invalid ccusage report');
	}
	if (!Array.isArray(daily)) return notice('Expected a daily ccusage report');
	if (!daily.length) return notice('No daily usage reported');
	const days = new Map<string, CatalogueItem>();
	for (const day of daily) {
		if (!validDate(day?.date) || !Number.isSafeInteger(day.totalTokens) || day.totalTokens < 0)
			continue;
		const { date, totalTokens, totalCost, modelBreakdowns } = day;
		if (days.has(date)) return notice('Multiple ccusage totals for the same day');
		const summary = `${totalTokens} tokens · ${costLabel(totalCost, modelBreakdowns)}`;
		days.set(date, {
			id: date,
			title: date,
			subtitle: summary,
			actions: [{ title: 'Copy Daily Summary', copy: `${date} · ${summary}` }],
		});
	}
	if (!days.size) return notice('No valid daily totals in the ccusage report');
	const items = [...days.values()].sort((a, b) => (b.id < a.id ? -1 : b.id > a.id ? 1 : 0));
	return { ttl: 300, items: items.slice(0, 500) };
}
