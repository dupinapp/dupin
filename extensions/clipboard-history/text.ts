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

export function utf8(text: string): number {
	let bytes = 0;
	for (let index = 0; index < text.length; index++) {
		const code = text.charCodeAt(index);
		if (code < 0x80) bytes += 1;
		else if (code < 0x800) bytes += 2;
		else if (code >= 0xd800 && code < 0xdc00 && (text.charCodeAt(index + 1) & 0xfc00) === 0xdc00) {
			bytes += 4;
			index++;
		} else bytes += 3;
	}
	return bytes;
}

export function clip(text: string, bytes: number, chars = Infinity, more = ''): string {
	const room = bytes - utf8(more);
	let used = 0;
	let shown = 0;
	let taken = 0;
	for (const char of text) {
		if (shown === chars) break;
		const code = char.codePointAt(0) ?? 0;
		const size = code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
		if (used + size > room) break;
		used += size;
		shown++;
		taken += char.length;
	}
	if (taken === text.length) return text;
	return taken === 0 ? '' : `${text.slice(0, taken)}${more}`;
}

export function characters(text: string): number {
	let count = 0;
	for (let index = 0; index < text.length; index++) {
		const code = text.charCodeAt(index);
		if (code >= 0xd800 && code < 0xdc00 && (text.charCodeAt(index + 1) & 0xfc00) === 0xdc00)
			index++;
		count++;
	}
	return count;
}

export function line(text: string, chars: number): string {
	let shown = '';
	for (const word of text.split(/\s+/u)) {
		if (!word) continue;
		shown = shown ? `${shown} ${word}` : word;
		if (shown.length >= chars && characters(shown) >= chars) break;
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

export function lines(text: string): number {
	const parts = text.split(/\r?\n/u);
	return parts.at(-1) === '' ? parts.length - 1 : parts.length;
}
