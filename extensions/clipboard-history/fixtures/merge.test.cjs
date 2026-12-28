const { beforeEach, expect, mock, test } = require('bun:test');

const records = new Map();
const blobs = new Map();
const get = mock((id) => records.get(id));
const readBlob = mock((handle) => blobs.get(handle));
const writeText = mock();
const usage = mock(() => ({ checkpoint: 'current' }));

mock.module('dupin', () => ({
	items: {},
	clipboard: { writeText },
	storage: { get, readBlob, usage },
}));

const { actions } = require('../main.ts');

function copy(text, copiedAt = Date.now()) {
	return { data: { kind: 'text', text, copiedAt }, blobs: [] };
}

function merge(ids, mergeSeparator) {
	return actions.merge({ ids }, { preferences: { retention: '1d', mergeSeparator } });
}

beforeEach(() => {
	mock.clearAllMocks();
	records.clear();
	blobs.clear();
	records.set('a', copy('first'));
	records.set('b', copy('second'));
});

test('reads only selected IDs and writes once in selection order for each separator', async () => {
	records.set('private', copy('unselected'));
	for (const separator of [undefined, 'newline', 'comma', 'space'])
		expect(await merge(['b', 'a'], separator)).toEqual({ type: 'hide' });
	expect(get.mock.calls.flat()).toEqual(['b', 'a', 'b', 'a', 'b', 'a', 'b', 'a']);
	expect(writeText.mock.calls.flat()).toEqual([
		'second\nfirst',
		'second\nfirst',
		'second,first',
		'second first',
	]);
});

test('invalid selections cannot read records or write the clipboard', async () => {
	for (const ids of [
		null,
		['a'],
		['a', 'a'],
		['a', 2],
		Array.from({ length: 65 }, (_, i) => String(i)),
	])
		expect((await merge(ids)).type).toBe('toast');
	expect(get).not.toHaveBeenCalled();
	expect(writeText).not.toHaveBeenCalled();
});

test('missing, expired, mixed and concurrently changed records leave the clipboard alone', async () => {
	records.set('expired', copy('old', 0));
	records.set('image', {
		data: { kind: 'image', copiedAt: Date.now() },
		blobs: [{ handle: 'private' }],
	});
	for (const id of ['missing', 'expired', 'image'])
		expect((await merge(['a', id])).type).toBe('toast');
	usage.mockReturnValueOnce({ checkpoint: 'old' });
	expect((await merge(['a', 'b'])).type).toBe('toast');
	expect(readBlob).not.toHaveBeenCalled();
	expect(writeText).not.toHaveBeenCalled();
});

test('decodes complete UTF-8 across chunk boundaries and refuses missing or invalid blobs', async () => {
	const text = 'a'.repeat(4095) + '🦉'.repeat(16000);
	const bytes = new TextEncoder().encode(text);
	records.set('a', { ...copy('prefix'), blobs: [{ handle: 'full', size: bytes.length }] });
	expect((await merge(['a', 'b'])).type).toBe('toast');
	blobs.set('full', bytes);
	expect((await merge(['a', 'b'])).type).toBe('hide');
	bytes[0] = 255;
	expect((await merge(['a', 'b'])).type).toBe('toast');
	expect(writeText.mock.calls).toEqual([[text + '\nsecond']]);
});

test('counts all separators and UTF-8 bytes before writing at the 64-item limit', async () => {
	const ids = Array.from({ length: 64 }, (_, i) => String(i));
	for (const id of ids) records.set(id, copy('é'.repeat(8191) + 'x'));
	records.set('0', copy('é'.repeat(8192)));
	expect((await merge(ids)).type).toBe('hide');
	records.set('1', copy('é'.repeat(8192)));
	expect((await merge(ids)).type).toBe('toast');
	expect(writeText).toHaveBeenCalledTimes(1);
});
