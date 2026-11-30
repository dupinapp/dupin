<script lang="ts">
	import Clip from '../components/Clip.svelte';
	import Footer from '../components/Footer.svelte';
	import Nav from '../components/Nav.svelte';
	import { features, type Recording } from '../recordings.ts';

	// Cards of different sizes, as a bento: the live backdrop demo is the big one, and each
	// recording opens in front of the page when picked. A card is a button, so Return and Space
	// open it; the dialog takes Esc and holds focus until it closes.
	// Sized so the cards close as a rectangle: the live demo takes 2×2 of four columns, and the
	// wide cards fill out the rows beside and below it.
	const sizes: Record<string, string> = {
		apps: 'wide',
	};

	// A card shows a recording of the app, or a still where there is none yet.
	type Card = {
		id: string;
		title: string;
		key?: string;
		poster: string;
		blurb: string;
		docs: string;
		recording?: Recording;
		still?: { src: string; alt: string };
	};

	const cards: Card[] = [
		...features.map((feature) => ({ ...feature, poster: feature.recording.poster })),
		{
			id: 'settings',
			title: 'Settings',
			poster: '/docs/images/settings/appearance-dark.png',
			blurb:
				'The theme, the backdrop behind the panel, hotkeys and extensions, in a window of its own; everything is also plain TOML.',
			docs: '/docs/features/settings/',
			still: {
				src: '/docs/images/settings/appearance-dark.png',
				alt: 'Settings → Appearance: a theme preview with palette, font, width, rows and corners, then the backdrop.',
			},
		},
	];

	let dialog = $state<HTMLDialogElement>();
	let open = $state<Card>();

	const show = (card: Card) => {
		open = card;
		dialog?.showModal();
	};
	const close = () => dialog?.close();
</script>

<Nav />
<main class="gallery">
	<header class="gallery-head">
		<h1 class="display">See Dupin work</h1>
		<p>Type into the panel, or pick a card to see a feature in the app.</p>
		<details class="real">
			<summary>Is the big panel a video?</summary>
			<p>
				No, it's running. The panel and the shader behind it are drawn by Rust compiled to WebAssembly,
				on your GPU through WebGPU: the backdrop is drawn by the same code the app uses, so what you type
				changes the shader as it would on your Mac. The other cards are recordings and screenshots of the app itself.
			</p>
		</details>
	</header>

	<div class="bento">
		<figure class="card live" data-launcher-demo="backdrops">
			<canvas id="dupin-backdrops" aria-label="A Dupin panel over its backdrop shader"></canvas>
			<figcaption>
				<strong>Backdrops</strong> run live here, on the Rust the app draws them with. Type to pick one;
				<kbd>↑</kbd> <kbd>↓</kbd> move and <kbd>↩</kbd> plays its entrance.
				<a href="/docs/features/shaders/">Write your own →</a>
			</figcaption>
		</figure>
		{#each cards as card (card.id)}
			<button type="button" class="card tile {sizes[card.id] ?? ''}" onclick={() => show(card)}>
				<!-- The whole recording, fitted in, over a blurred copy that fills whatever shape the card
				     has, so the panel is never cut at the card's edge. -->
				<img class="tile-fill" src={card.poster} alt="" loading="lazy" />
				<img class="tile-shot" src={card.poster} alt="" loading="lazy" />
				<span class="tile-label">
					{card.title}{#if card.key}&nbsp;<kbd>{card.key}</kbd>{/if}
				</span>
			</button>
		{/each}
	</div>
</main>
<Footer />

<dialog bind:this={dialog} class="feature" onclose={() => (open = undefined)} onclick={(event) => event.target === dialog && close()}>
	{#if open}
		<div class="feature-body">
			<button type="button" class="feature-close" aria-label="Close" onclick={close}>×</button>
			<h2>{open.title}</h2>
			<p>{open.blurb}</p>
			{#if open.recording}
				<Clip
					class="feature-clip"
					src={open.recording.src}
					poster={open.recording.poster}
					width={680}
					height={578}
					preload="auto"
					label={open.recording.label}
				/>
			{:else if open.still}
				<img class="feature-still" src={open.still.src} alt={open.still.alt} />
			{/if}
			<a class="feature-docs" href={open.docs}>Read the docs →</a>
		</div>
	{/if}
</dialog>

<style>
	.gallery {
		max-width: 1040px;
		margin: 0 auto;
		padding: 56px 20px 72px;
	}

	.gallery-head {
		margin-bottom: 32px;
	}

	.gallery-head p {
		color: var(--fg-muted);
	}

	.real {
		max-width: 640px;
		color: var(--fg-dim);
		font-size: 14px;
	}

	.real summary {
		cursor: pointer;
		color: var(--fg-muted);
	}

	.real p {
		margin: 8px 0 0;
		color: var(--fg-dim);
		line-height: 1.6;
	}

	.bento {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		grid-auto-rows: 200px;
		grid-auto-flow: dense;
		gap: 12px;
	}

	.card {
		position: relative;
		overflow: hidden;
		margin: 0;
		border: 1px solid var(--border);
		border-radius: var(--radius-lg);
		background: var(--bg-card);
	}

	.live {
		grid-column: span 2;
		grid-row: span 2;
		display: flex;
		flex-direction: column;
		justify-content: center;
		gap: 12px;
		padding: 16px;
	}

	.live canvas {
		display: block;
		width: 100%;
	}

	.live figcaption {
		color: var(--fg-dim);
		font-size: 13px;
		line-height: 1.5;
	}

	.live figcaption strong {
		color: var(--fg);
	}

	.tile {
		padding: 0;
		cursor: pointer;
		color: inherit;
		font: inherit;
		text-align: left;
		transition:
			transform 0.2s var(--ease-out),
			border-color 0.2s ease;
	}

	.tile:hover,
	.tile:focus-visible {
		transform: scale(1.015);
		border-color: var(--border-strong);
	}

	.tile.wide {
		grid-column: span 2;
	}

	.tile img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
	}

	.tile-fill {
		object-fit: cover;
		filter: blur(24px) brightness(0.55);
		transform: scale(1.15);
	}

	.tile-shot {
		object-fit: contain;
		padding: 6px 6px 30px;
	}

	.tile-label {
		position: absolute;
		left: 0;
		right: 0;
		bottom: 0;
		padding: 40px 16px 14px;
		background: linear-gradient(transparent, rgba(0, 0, 0, 0.85));
		font-weight: 600;
	}

	.feature {
		width: min(760px, calc(100vw - 32px));
		max-height: calc(100vh - 48px);
		padding: 0;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-lg);
		background: var(--bg-elev);
		color: var(--fg);
	}

	.feature[open] {
		animation: rise 0.22s var(--ease-out);
	}

	.feature::backdrop {
		background: rgba(0, 0, 0, 0.55);
		backdrop-filter: blur(14px);
	}

	.feature-body {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 28px;
	}

	.feature-body h2 {
		margin: 0;
	}

	.feature-body p {
		margin: 0;
		color: var(--fg-muted);
	}

	.feature-still,
	.feature-body :global(.feature-clip) {
		width: 100%;
		height: auto;
		border-radius: var(--radius);
	}

	.feature-close {
		position: absolute;
		top: 16px;
		right: 16px;
		width: 32px;
		height: 32px;
		border: 0;
		border-radius: 50%;
		background: transparent;
		color: var(--fg-muted);
		font-size: 22px;
		cursor: pointer;
	}

	.feature-docs {
		color: var(--accent);
	}

	@keyframes rise {
		from {
			opacity: 0;
			transform: scale(0.96) translateY(8px);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.feature[open] {
			animation: none;
		}
		.tile {
			transition: none;
		}
	}

	@media (max-width: 760px) {
		.bento {
			grid-template-columns: minmax(0, 1fr);
			grid-auto-rows: 180px;
		}
		.live,
		.tile.wide {
			grid-column: auto;
			grid-row: auto;
		}
		.live {
			grid-row: span 3;
		}
	}
</style>
