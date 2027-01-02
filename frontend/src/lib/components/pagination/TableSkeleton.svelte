<script lang="ts">
	/**
	 * A skeleton in the shape of the list it replaces, so the page does not jump
	 * when data arrives.
	 *
	 * Two shapes, one source: a row of column-width bars on a wide screen, and a
	 * stack of cards below 40rem to match what the rows become. Drawing the table
	 * shape at 390px would promise a layout the data is not going to take.
	 */
	let { rows = 6, columns = 4 }: { rows?: number; columns?: number } = $props();
</script>

<div class="flex flex-col" aria-hidden="true">
	{#each Array.from({ length: rows }, (_, row) => row) as row (row)}
		<div class="skeleton-row" style="--columns: {columns}">
			{#each Array.from({ length: columns }, (_, column) => column) as column (column)}
				<div
					class="skeleton-bar"
					style="width: {column === 0 ? 70 : 40 + ((row + column) % 4) * 12}%"
				></div>
			{/each}
		</div>
	{/each}
</div>

<style>
	.skeleton-row {
		display: grid;
		gap: 1.5rem;
		padding: 0.875rem 1.25rem;
		border-bottom: 1px solid var(--p-line);
		grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
	}

	.skeleton-bar {
		height: 0.875rem;
		border-radius: 0.25rem;
		background: var(--p-sunken);
	}

	@media (max-width: 39.999rem) {
		.skeleton-row {
			display: flex;
			flex-direction: column;
			gap: 0.5rem;
			padding: 0.875rem;
			border: 1px solid var(--p-line);
			border-radius: var(--radius-card);
			background: var(--p-raised);
			box-shadow: var(--p-shadow);
		}

		.skeleton-row:last-child {
			border-bottom: 1px solid var(--p-line);
		}
	}
</style>
