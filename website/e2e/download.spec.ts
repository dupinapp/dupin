import { expect, test } from 'playwright/test';

for (const [agent, expected] of [
	['X11; Linux x86_64', 'linux'],
	['Macintosh; Intel Mac OS X 10_15_7', 'macos'],
	['Linux; Android 14', ''],
	['Windows NT 10.0; Win64; x64', ''],
]) {
	test(`download selection for ${agent}`, async ({ browser, baseURL }) => {
		const page = await browser.newPage({
			baseURL,
			userAgent: `Mozilla/5.0 (${agent})`,
			hasTouch: false,
		});
		try {
			for (const route of ['/docs/', '/download/']) {
				await page.goto(route);
				const platform = page.getByRole('combobox', { name: 'Operating system' });
				await expect(platform).toHaveValue(expected);
				await platform.selectOption('linux');
				for (const [label, arch] of [
					['x64', 'x86_64'],
					['ARM64', 'aarch64'],
				]) {
					const archive = page.getByRole('link', { name: `Download Linux ${label}` });
					await expect(archive).toHaveAttribute(
						'href',
						new RegExp(`/dupin-linux-${arch}\\.tar\\.gz$`),
					);
					await expect(
						page.getByRole('link', { name: `SHA-256 for Linux ${label}` }),
					).toHaveAttribute('href', `${await archive.getAttribute('href')}.sha256`);
				}
				await platform.selectOption('macos');
				await expect(page.locator('a[href$="/Dupin.dmg"]').first()).toBeVisible();
			}
		} finally {
			await page.close();
		}
	});
}

test('Linux downloads work without JavaScript', async ({ browser, baseURL }) => {
	const page = await browser.newPage({ baseURL, javaScriptEnabled: false });
	try {
		await page.goto('/docs/linux/');
		await expect(page.getByRole('link', { name: /Download Linux/ })).toHaveCount(2);
	} finally {
		await page.close();
	}
});
