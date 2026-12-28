export function cyrb53(text: string): string {
	let h1 = 0xdeadbeef;
	let h2 = 0x41c6ce57;
	for (let index = 0; index < text.length; index++) {
		const code = text.charCodeAt(index);
		h1 = Math.imul(h1 ^ code, 2654435761);
		h2 = Math.imul(h2 ^ code, 1597334677);
	}
	h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909);
	h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909);
	return (4294967296 * (2097151 & h2) + (h1 >>> 0)).toString(36);
}

function width(code: number): number {
	return code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
}

export function utf8(text: string): number {
	let bytes = 0;
	for (let i = 0; i < text.length; i++) {
		const code = text.codePointAt(i) ?? 0;
		bytes += width(code);
		if (code > 0xffff) i++;
	}
	return bytes;
}

export function clip(text: string, bytes: number, chars = Infinity, more = ''): string {
	const room = bytes - utf8(more);
	let used = 0;
	let end = 0;
	for (let i = 0, shown = 0; i < text.length; shown++) {
		const code = text.codePointAt(i) ?? 0;
		used += width(code);
		if (shown === chars || used > bytes) return end ? text.slice(0, end) + more : '';
		i += code > 0xffff ? 2 : 1;
		if (used <= room) end = i;
	}
	return text;
}

export function line(text: string, chars: number): string {
	let shown = '';
	let gap = false;
	let count = 0;
	for (const char of text) {
		if (/\s/u.test(char)) {
			gap = shown.length > 0;
			continue;
		}
		if (gap) {
			shown += ' ';
			count++;
			gap = false;
		}
		shown += char;
		if (++count > chars) break;
	}
	return shown;
}

export function plural(count: number, one: string, many: string): string {
	return `${count} ${count === 1 ? one : many}`;
}

export function finderSize(bytes: number): string {
	const units = ['KB', 'MB', 'GB', 'TB'];
	if (bytes < 1000) return `${bytes} B`;
	let value = bytes / 1000;
	let unit = 0;
	while (value >= 999.95 && unit + 1 < units.length) {
		value /= 1000;
		unit++;
	}
	return `${value < 10 ? value.toFixed(1) : value.toFixed(0)} ${units[unit]}`;
}

export function lengthLabel(text: string): string {
	let lines = text.endsWith('\n') ? 0 : 1;
	let chars = 0;
	for (let i = 0; i < text.length; i++) {
		const code = text.codePointAt(i) ?? 0;
		if (code === 10) lines++;
		if (code > 0xffff) i++;
		chars++;
	}
	return lines > 1 ? plural(lines, 'line', 'lines') : plural(chars, 'character', 'characters');
}
