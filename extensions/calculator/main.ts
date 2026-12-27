import { calculator } from 'dupin';
import type { Calculation, CalculationPart, Item } from 'dupin';

const MAX_QUERY_BYTES = 256;
const MAX_PARENTHESIS_DEPTH = 16;

const OPERATORS = ['+', '-', '−', '*', '×', '/', '÷', '∕', '^', '%', '!', '('];
const SYMBOLS = ['$', '€', '£', '¥', '₺'];
const PUNCTUATION = new Set([
	'+',
	'-',
	'−',
	'*',
	'×',
	'/',
	'÷',
	'∕',
	'^',
	'%',
	'!',
	'.',
	',',
	'_',
	'°',
	' ',
]);
const CONNECTORS = new Set(['to', 'in', 'as']);
const TEMPERATURES = new Set(['f', 'F', '°F', 'c', 'C', '°C']);
const PLAIN_NUMBER = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const EURO_AMOUNT = new RegExp(
	`€\\s*(0x${mantissa('0-9a-fA-F')}|(?:0[bo])?${mantissa('0-9')}(?:[eE][+-]?\\d[\\d,_]*)?)`,
	'gu',
);
const LETTER = /^\p{Alphabetic}$/u;

const CURRENCY_NAMES: Record<string, string> = {
	'€': 'EUR',
	'£': 'GBP',
	'¥': 'JPY',
	$: 'USD',
	US$: 'USD',
	dollar: 'USD',
	dollars: 'USD',
	euro: 'EUR',
	euros: 'EUR',
	AU$: 'AUD',
	HK$: 'HKD',
	NZ$: 'NZD',
	zł: 'PLN',
	zl: 'PLN',
	'₺': 'TRY',
	TL: 'TRY',
};
const SIGNS: Record<string, string> = { EUR: '€', GBP: '£', JPY: '¥', USD: '$' };

type Answer = { display: string; number: string } | { display: string; number?: undefined };

export async function search(query: string): Promise<Item[]> {
	if (bytes(query) > MAX_QUERY_BYTES) return [];
	const source = query.trim();
	const answer = await calculate(source);
	if (!answer) return [];
	const row: Item = { id: 'answer', title: source, answer: answer.display };
	if (answer.number !== undefined) row.actions = [{ title: 'Copy number', copy: answer.number }];
	return [row];
}

async function calculate(source: string): Promise<Answer | null> {
	if (!isExpression(source, { currency: true, bareAmount: couldBeCurrencyAmount(source) }))
		return null;
	const input = euroSignAsUnit(uppercaseTemperatureUnits(source));
	const result = await calculator.evaluate(input);
	if (!result) return null;
	if (!result.exchange) {
		return isExpression(source, { currency: false, bareAmount: false })
			? { display: displayResult(result), number: result.number }
			: null;
	}
	let exchange = result.exchange;
	if (exchange.status !== 'ok') return withoutRate(exchange);
	let amount: string;
	let number = result.number;
	const code = resultCurrency(result, exchange.currencies);
	if (code) {
		const explicit = words(source).some((word) => CONNECTORS.has(word));
		const target = explicit ? code : 'EUR';
		const precision = ['ISK', 'JPY', 'KRW'].includes(target) ? 0 : 2;
		const fraction = await calculator.evaluate(`(${input}) to ${target} to decimal to fraction`);
		exchange = fraction?.exchange ?? exchange;
		if (exchange.status !== 'ok') return withoutRate(exchange);
		let units = fraction && roundedMinorUnits(fraction.number, precision);
		if (units === null) {
			const direction = result.number.startsWith('-') ? -1n : 1n;
			const scale = direction * 10n ** BigInt(precision);
			const scaled = await calculator.evaluate(
				`(${input}) * ${scale} to ${target} to decimal to 0dp`,
			);
			if (!scaled) return null;
			exchange = scaled.exchange ?? exchange;
			if (exchange.status !== 'ok') return withoutRate(exchange);
			if (!/^-?\d+$/.test(scaled.number)) return null;
			units = BigInt(scaled.number) * direction;
		}
		number = formatMinorUnits(units, precision);
		const grouped = groupDigits(number);
		const sign = SIGNS[target];
		amount = sign ? `≈ ${sign}${grouped}` : `≈ ${grouped} ${target}`;
	} else {
		amount = displayResult(result);
	}
	const status = exchange.stale ? 'Cached ECB rate' : 'ECB rate';
	return { display: `${amount}\n${status} ${exchange.date}`, number };
}

function withoutRate(
	exchange: { status: 'unavailable' } | { status: 'missing'; currency: string },
): Answer {
	return exchange.status === 'unavailable'
		? { display: 'Exchange rates unavailable' }
		: { display: `No ECB rate for ${exchange.currency}` };
}

function isExpression(
	source: string,
	{ currency, bareAmount }: { currency: boolean; bareAmount: boolean },
): boolean {
	if (bytes(source) > MAX_QUERY_BYTES || !/[0-9]/.test(source) || PLAIN_NUMBER.test(source)) {
		return false;
	}
	let depth = 0;
	for (const char of source) {
		if (char === '(' && depth < MAX_PARENTHESIS_DEPTH) depth += 1;
		else if (char === ')' && depth > 0) depth -= 1;
		else if (PUNCTUATION.has(char)) continue;
		else if (currency && SYMBOLS.includes(char)) continue;
		else if (/[0-9]/.test(char) || (LETTER.test(char) && char !== 'λ')) continue;
		else return false;
	}
	const unsigned = source.replace(/^[+\-−]+/u, '');
	return (
		depth === 0 &&
		(bareAmount ||
			OPERATORS.some((operator) => unsigned.includes(operator)) ||
			words(source).some((word) => CONNECTORS.has(word) || word === 'mod'))
	);
}

function couldBeCurrencyAmount(source: string): boolean {
	return (
		SYMBOLS.some((symbol) => source.includes(symbol)) || /(?:^|[^A-Za-z])[A-Za-z]{3}$/.test(source)
	);
}

function uppercaseTemperatureUnits(source: string): string {
	const parts = words(source);
	if (parts.length < 3) return source;
	const [from, connector, to] = parts.slice(-3);
	if (!TEMPERATURES.has(from) || !CONNECTORS.has(connector) || !TEMPERATURES.has(to)) return source;
	const value = parts.slice(0, -3).join(' ');
	return `${value} ${asciiUpper(from)} ${connector} ${asciiUpper(to)}`;
}

function mantissa(digits: string): string {
	const part = `[${digits}][${digits},_]*`;
	return `(?:(?:${part})?\\.[${digits},_]*(?:\\(${part}\\))?|${part})`;
}

function euroSignAsUnit(input: string): string {
	return input.replace(EURO_AMOUNT, '(EUR*$1)');
}

function resultCurrency(result: Calculation, currencies: string[]): string | null {
	const parts = result.parts.filter((part) => part.text !== 'approx. ');
	if (parts.length !== 2) return null;
	const symbol = unitOf(parts[0], parts[1]);
	if (symbol === null) return null;
	const code = asciiUpper(Object.hasOwn(CURRENCY_NAMES, symbol) ? CURRENCY_NAMES[symbol] : symbol);
	return currencies.includes(code) ? code : null;
}

function unitOf(first: CalculationPart, second: CalculationPart): string | null {
	if (first.kind === 'ident' && second.kind === 'number') return first.text.trim();
	if (first.kind === 'number' && second.kind === 'ident') return second.text.trim();
	return null;
}

function roundedMinorUnits(number: string, precision: number): bigint | null {
	const fraction = parseFraction(number);
	if (!fraction) return null;
	const [numerator, denominator] = fraction;
	const negative = numerator < 0n;
	const scaled = (negative ? -numerator : numerator) * 10n ** BigInt(precision);
	let whole = scaled / denominator;
	if ((scaled % denominator) * 2n >= denominator) whole += 1n;
	return negative ? -whole : whole;
}

function formatMinorUnits(units: bigint, precision: number): string {
	const digits = (units < 0n ? -units : units).toString().padStart(precision + 1, '0');
	const sign = units < 0n ? '-' : '';
	if (precision === 0) return `${sign}${digits}`;
	return `${sign}${digits.slice(0, -precision)}.${digits.slice(-precision)}`;
}

function parseFraction(number: string): [bigint, bigint] | null {
	const match = /^(-?\d+)(?:\/(\d+))?$/.exec(number);
	if (!match) return null;
	const denominator = match[2] === undefined ? 1n : BigInt(match[2]);
	if (denominator === 0n) return null;
	return [BigInt(match[1]), denominator];
}

function displayResult(result: Calculation): string {
	return result.parts
		.map((part) => (part.kind === 'number' ? groupDigits(part.text) : part.text))
		.join('');
}

function groupDigits(number: string): string {
	const match = /^(-?)(\d{4,})(\.\d+)?$/.exec(number);
	if (!match) return number;
	const [, sign, digits, fraction = ''] = match;
	let grouped = sign;
	for (let index = 0; index < digits.length; index += 1) {
		if (index !== 0 && (digits.length - index) % 3 === 0) grouped += ',';
		grouped += digits[index];
	}
	return grouped + fraction;
}

function words(text: string): string[] {
	return text.split(/\s+/u).filter((word) => word !== '');
}

function asciiUpper(text: string): string {
	return text.replace(/[a-z]/g, (char) => char.toUpperCase());
}

function bytes(text: string): number {
	let total = 0;
	for (const char of text) {
		const code = char.codePointAt(0) ?? 0;
		total += code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
	}
	return total;
}
