<script lang="ts">
	import { onMount } from 'svelte';
	import { channels, downloadChannel, releasesUrl } from '../site.ts';

	let { platform = $bindable(''), compact = false }: { platform?: string; compact?: boolean } = $props();

	const linuxRelease = `${releasesUrl}/download/linux-experimental-3be3e18`;
	const builds = [
		{ label: 'x64', arch: 'x86_64' },
		{ label: 'ARM64', arch: 'aarch64' },
	];

	onMount(() => {
		if (platform === 'linux') return;
		const agent = navigator.userAgent;
		if (/Android|iPhone|iPad|iPod|CrOS/i.test(agent)) {
			platform = '';
			return;
		}
		if (/Linux/i.test(agent)) platform = 'linux';
		else if (/Macintosh/i.test(agent) && navigator.maxTouchPoints < 2) platform = 'macos';
		else platform = '';
	});
</script>

<div class="picker">
	<label>
		Operating system
		<select bind:value={platform}>
			<option value="">Choose a platform</option>
			<option value="macos">macOS · Apple silicon</option>
			<option value="linux">Linux · Experimental</option>
		</select>
	</label>
	{#if platform === 'linux'}
		<div class="choices">
			{#each builds as build (build.arch)}
				{@const archive = `${linuxRelease}/dupin-linux-${build.arch}.tar.gz`}
				<div>
					<a class="archive" href={archive}>Download Linux {build.label}</a>
					<span>{build.arch} · <a href={archive + '.sha256'} aria-label={`SHA-256 for Linux ${build.label}`}>SHA-256</a></span>
				</div>
			{/each}
		</div>
		<span>Run <code>uname -m</code> to check your architecture. Requires GTK 4.</span>
	{:else if compact && platform === 'macos'}
		<a class="archive" href={channels[downloadChannel].dmg}>Download macOS {channels[downloadChannel].label} · Apple silicon</a>
	{/if}
</div>

<style>
	.picker, label, .choices > div {
		display: grid;
		gap: 8px;
	}
	.picker {
		width: 100%;
		gap: 16px;
		font-size: 14px;
	}
	label, .picker span { color: var(--fg-muted); }
	select {
		width: 100%;
		min-width: 0;
		padding: 10px 12px;
		font: inherit;
		color: var(--fg);
		background: var(--bg-elev);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-sm);
	}
	.choices {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 215px), 1fr));
		gap: 16px;
	}
	.picker .archive {
		padding: 12px;
		text-align: center;
		border-radius: var(--radius-sm);
		background: var(--accent-btn);
		color: white;
		font-weight: 600;
		text-decoration: none;
	}
	.picker .archive:hover { background: var(--accent-btn-hover); }
</style>
