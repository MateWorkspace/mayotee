<script lang="ts">
	/**
	 * A complete offset paginator.
	 *
	 * Previous, numbered pages, and next, plus the page size. It needs
	 * `total`, which every list endpoint now reports; without it the page count is
	 * unknown and only "next" can be offered honestly.
	 */
	import { ChevronLeft, ChevronRight } from 'lucide-svelte';
	import Select from '../ui/Select.svelte';
	import { page_count, page_of, page_window } from '#lib/utils/pagination';

	interface PaginationProps {
		limit: number;
		offset: number;
		total: number;
		/** Page sizes offered in the select. */
		sizes?: readonly number[];
		on_change: (next: { limit: number; offset: number }) => void;
	}

	let { limit, offset, total, sizes = [10, 25, 50, 100], on_change }: PaginationProps = $props();

	const lastPage = $derived(page_count(total, limit));
	const current = $derived(page_of(offset, limit));
	const window = $derived(page_window(current, lastPage));

	const from = $derived(total === 0 ? 0 : Math.min(offset + 1, total));
	const to = $derived(Math.min(offset + limit, total));

	const goToPage = (page: number): void => {
		const clamped = Math.min(Math.max(page, 1), lastPage);
		on_change({ limit, offset: (clamped - 1) * limit });
	};

	const STEP_BUTTON =
		'inline-flex control-sm w-9 items-center justify-center rounded-[var(--radius-control)] ' +
		'border border-line-strong text-ink-soft transition-colors duration-150 ' +
		'control-hover:bg-hover control-hover:text-ink active:translate-y-px ' +
		'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus ' +
		'disabled:pointer-events-none disabled:opacity-40';
</script>

<div
	class="flex flex-wrap items-center justify-between gap-4 px-5 py-3 text-[0.8125rem] text-ink-soft"
>
	<div class="flex items-center gap-2">
		<!--
			An empty `sizes` list is how a page says its size is not the caller's to
			choose: the control disappears and only the position remains.
		-->
		{#if sizes.length > 0}
			<span class="text-muted">Rows</span>
			<div class="w-[4.75rem]">
				<Select
					id="pagination-limit"
					label={undefined}
					value={limit}
					size="sm"
					on_change={(value) => on_change({ limit: Number(value), offset: 0 })}
				>
					{#each sizes as size (size)}
						<option value={size}>{size}</option>
					{/each}
				</Select>
			</div>
		{/if}
		<span class="text-muted tabular">
			{#if total === 0}
				0 of 0
			{:else}
				{from} to {to} of {total}
			{/if}
		</span>
	</div>

	<nav class="flex items-center gap-1" aria-label="Pagination">
		<button
			type="button"
			class={STEP_BUTTON}
			aria-label="Previous page"
			disabled={current <= 1}
			onclick={() => goToPage(current - 1)}
		>
			<ChevronLeft size={15} strokeWidth={2} />
		</button>

		{#each window as entry, index (entry === null ? `gap-${index}` : entry)}
			{#if entry === null}
				<span class="px-1 text-muted" aria-hidden="true">…</span>
			{:else}
				{@const active = entry === current}
				<button
					type="button"
					class="inline-flex control-sm min-w-9 items-center justify-center rounded-[var(--radius-control)]
						px-2 text-[0.8125rem] transition-colors duration-150
						focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus
						{active
						? 'bg-brand font-medium text-on-brand control-hover:bg-brand-hover'
						: 'border border-line-strong text-ink-soft control-hover:bg-hover control-hover:text-ink'}"
					aria-label="Page {entry}"
					aria-current={active ? 'page' : undefined}
					onclick={() => goToPage(entry)}
				>
					{entry}
				</button>
			{/if}
		{/each}

		<button
			type="button"
			class={STEP_BUTTON}
			aria-label="Next page"
			disabled={current >= lastPage}
			onclick={() => goToPage(current + 1)}
		>
			<ChevronRight size={15} strokeWidth={2} />
		</button>
	</nav>
</div>
