<script lang="ts">
	/**
	 * A card surface for a list.
	 *
	 * Tables come before cards for data in this app: a table may run wider than
	 * any prose measure, and one container recipe keeps every list aligned. On a
	 * phone the rows stack into cards inside this one, so the surface keeps the
	 * space they need rather than clipping the first and last to its edge.
	 */
	import type { Snippet } from 'svelte';

	let {
		toolbar,
		footer,
		children
	}: {
		toolbar?: Snippet;
		footer?: Snippet;
		children: Snippet;
	} = $props();
</script>

<section
	class="overflow-hidden rounded-[var(--radius-card)] border border-line bg-raised shadow-card"
>
	{#if toolbar}
		<div class="border-b border-line px-5 py-3">{@render toolbar()}</div>
	{/if}

	<div class="list-body overflow-x-auto">{@render children()}</div>

	{#if footer}
		<div class="border-t border-line">{@render footer()}</div>
	{/if}
</section>

<style>
	/* A wide table scrolls inside this box; a stacked card list grows with it. */
	@media (max-width: 39.999rem) {
		.list-body {
			overflow-x: clip;
			padding: 0.75rem;
		}
	}
</style>
