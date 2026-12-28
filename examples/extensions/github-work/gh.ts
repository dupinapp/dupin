import { exec } from 'dupin';

const REPOSITORY_PATH = '[A-Za-z0-9-]{1,39}\\/(?!\\.{1,2}(?:\\/|$))[A-Za-z0-9._-]{1,100}';

export const REPOSITORY = new RegExp(`^${REPOSITORY_PATH}$`);
export const PULL = new RegExp(
	`^https:\\/\\/github\\.com\\/${REPOSITORY_PATH}\\/pull\\/[1-9][0-9]{0,9}$`,
);
export const ISSUE = new RegExp(
	`^https:\\/\\/github\\.com\\/${REPOSITORY_PATH}\\/issues\\/[1-9][0-9]{0,9}$`,
);

export async function list<T>(
	profile: string,
	inputs?: Record<string, string>,
	codes: number[] = [0],
): Promise<T[] | undefined> {
	const result = await exec.run(profile, inputs);
	if (result.code === null || !codes.includes(result.code) || result.truncated) return undefined;
	let results: unknown;
	try {
		results = JSON.parse(result.stdout ?? '');
	} catch {
		return undefined;
	}
	if (!Array.isArray(results)) return undefined;
	return (results as unknown[]).filter((item) => typeof item === 'object' && item !== null) as T[];
}

export function oneLine(value: unknown, length = 120): string {
	const text = typeof value === 'string' ? value.replace(/[\p{Cc}\p{Cf}\s]+/gu, ' ').trim() : '';
	return Array.from(text).slice(0, length).join('');
}
