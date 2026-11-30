<script lang="ts">
	import { features } from '../recordings.ts';
</script>

<!-- The launcher's own panel from dupin-panel, built for the browser and started by
     src/client/launcher-demo.ts. The apps recording's poster stands in until it draws, and again
     if this browser can't. -->
<figure class="try" data-launcher-demo="apps">
	<div class="try-still" data-demo-fallback>
		<img src={features[0]!.recording.poster} alt="The Dupin panel." />
	</div>
	<canvas id="dupin-demo" aria-label="Dupin launcher demo" hidden></canvas>
	<figcaption>
		Type <kbd>ma</kbd> for Maps or <kbd>?</kbd> for keywords; <kbd>↑</kbd> <kbd>↓</kbd> move and
		<kbd>↩</kbd> shows what would open.
		<details>
			<summary>Is this a video?</summary>
			No, it's running: Dupin's own panel and search, written in Rust and compiled to WebAssembly, drawn on
			your GPU through WebGPU over a sample list of apps, with a plain card where the app has Liquid Glass.
		</details>
	</figcaption>
</figure>

<style>
	.try {
		max-width: 680px;
		min-height: 420px;
		margin: 0 auto;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.try canvas:not([hidden]),
	.try-still:not([hidden]) {
		display: block;
		width: 100%;
	}

	.try-still img {
		display: block;
		width: 100%;
		border-radius: var(--radius);
	}

	/* The panel keeps its field at the top as its list grows and shrinks, as the app's does; the
	   caption stays below the space the panel can take. */
	.try figcaption {
		margin-top: auto;
		color: var(--fg-dim);
		font-size: 13px;
		line-height: 1.5;
	}

	.try summary {
		margin-top: 6px;
		cursor: pointer;
		color: var(--fg-muted);
	}
</style>
