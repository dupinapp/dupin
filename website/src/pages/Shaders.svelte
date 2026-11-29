<script lang="ts">
	import { onMount } from 'svelte';
	import Footer from '../components/Footer.svelte';
	import Nav from '../components/Nav.svelte';

	// Built by `just web-demo` into public/demo: Rune drawing the panel and dupin-backdrop drawing
	// the shader, the crates the app is built from.
	const demo = '/demo/app.js';

	let failed = $state<string>();

	// The panel is used by typing, as the app's is after its hotkey: once Rune has mirrored the
	// query field into the page, focus it. Rune leaves an inline canvas unfocused, and Tab skips
	// the field inside it, so nothing else puts the keyboard there. The field can appear frames
	// later; `wanted` says whether the visitor's focus is still where it was, so a late field never
	// pulls back someone who has moved on.
	function focusField(deadline: number, wanted: () => boolean) {
		if (!wanted()) return;
		const field = document.querySelector<HTMLElement>('[data-rune-a11y] [aria-label="Search backdrops"]');
		if (field) field.focus({ preventScroll: true });
		else if (performance.now() < deadline) requestAnimationFrame(() => focusField(deadline, wanted));
	}

	// Rune keeps Tab inside its app, cycling back to the only field, so a keyboard user who is in
	// the demo couldn't leave it. Tab and Shift+Tab there go to the page's next and previous stops.
	function leaveOnTab(event: KeyboardEvent, stage: HTMLElement) {
		if (event.key !== 'Tab' || event.altKey || event.ctrlKey || event.metaKey) return;
		const active = document.activeElement;
		const inDemo =
			stage.contains(active) ||
			active?.closest('[data-rune-a11y]') ||
			active?.getAttribute('aria-label') === 'Search backdrops';
		if (!inDemo) return;
		const stops = [...document.querySelectorAll<HTMLElement>('a[href], button, input, select, textarea, [tabindex]')].filter(
			(el) => el.tabIndex >= 0 && !stage.contains(el) && !el.closest('[data-rune-a11y]') && el.getClientRects().length > 0,
		);
		const after = (el: HTMLElement) => stage.compareDocumentPosition(el) & Node.DOCUMENT_POSITION_FOLLOWING;
		const next = event.shiftKey ? stops.filter((el) => !after(el)).at(-1) : stops.find(after);
		if (!next) return;
		event.preventDefault();
		event.stopImmediatePropagation();
		next.focus();
	}

	onMount(() => {
		const stage = document.querySelector<HTMLElement>('.shaders-stage');
		const onKey = (event: KeyboardEvent) => stage && leaveOnTab(event, stage);
		window.addEventListener('keydown', onKey, { capture: true });
		const canvas = document.getElementById('dupin-backdrops');
		// Tab onto the canvas goes on to the field inside it, the way back in after leaving.
		canvas?.addEventListener('focus', () =>
			focusField(performance.now() + 1000, () => document.activeElement === canvas),
		);
		canvas?.addEventListener('runegpufallback', (event) => {
			failed = (event as CustomEvent<{ reason?: string }>).detail?.reason ?? 'no GPU';
		});
		import(/* @vite-ignore */ demo)
			.then((module: { default: () => Promise<unknown> }) => module.default())
			.then(() =>
				focusField(performance.now() + 5000, () =>
					[null, document.body, canvas].includes(document.activeElement),
				),
			)
			.catch((error: unknown) => {
				failed = String(error);
			});
		return () => window.removeEventListener('keydown', onKey, { capture: true });
	});
</script>

<Nav />
<main class="shaders">
	<header class="shaders-head">
		<h1 class="display">Backdrops</h1>
		<p>
			A backdrop is a WGSL shader Dupin draws behind its panel. Type into the panel below:
			<kbd>↑</kbd> and <kbd>↓</kbd> pick a shader and <kbd>↩</kbd> plays its entrance again.
		</p>
	</header>
	<div class="shaders-stage">
		<canvas id="dupin-backdrops" aria-label="A Dupin panel over its backdrop shader"></canvas>
	</div>
	{#if failed}
		<p class="shaders-note">This browser couldn't start WebGPU or WebGL2, so the demo can't draw ({failed}).</p>
	{:else}
		<p class="shaders-note">
			Drawn in your browser by the same Rust the app draws its panel with, so a shader looks here as it
			does behind the panel, over a plain card where the app has Liquid Glass.
			<a href="/docs/features/shaders/">Write your own</a>.
		</p>
	{/if}
</main>
<Footer />

<style>
	.shaders {
		max-width: 760px;
		margin: 0 auto;
		padding: 48px 20px 64px;
	}
	.shaders-head p,
	.shaders-note {
		color: var(--text-secondary, inherit);
		line-height: 1.6;
	}
	.shaders-stage {
		margin: 32px 0 16px;
	}
	.shaders-stage canvas {
		display: block;
		width: 100%;
		max-width: 680px;
		margin: 0 auto;
	}
</style>
