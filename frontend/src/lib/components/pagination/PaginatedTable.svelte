<script lang="ts" generics="T">
	import type { Snippet } from 'svelte';
	import { ChevronDown, ListFilter, RotateCcw } from 'lucide-svelte';
	import Button from '../ui/Button.svelte';
	import DataCard from './DataCard.svelte';
	import DataTable from './DataTable.svelte';
	import Pagination from './Pagination.svelte';
	import SearchInput from './SearchInput.svelte';
	import StateMessage from '../ui/StateMessage.svelte';
	import UpdatingOverlay from './UpdatingOverlay.svelte';
	import { navigating, page as currentPage } from '$app/state';
	import { is_same_route_refresh } from '#lib/utils/nav';
	import type { Column } from './types';

	interface PagePosition {
		limit: number;
		offset: number;
	}

	let {
		rows,
		columns,
		content,
		caption,
		row_key,
		empty,
		page,
		search_value,
		search_placeholder,
		on_search,
		on_reset,
		on_page_change,
		filters,
		actions,
		sizes,
		cell,
		cell_column = 'name',
		lead_column,
		hide_header,
		on_row_click,
		row_selected,
		min_width
	}: {
		rows: readonly T[];
		/**
		 * Columns for the default body, which draws a table.
		 *
		 * A list that draws something other than a table — a marketplace's card grid
		 * — supplies `content` instead and leaves this out. The toolbar, the search,
		 * the paging, and the empty state are still the frame's, so a page changes
		 * its body alone rather than re-implementing the list.
		 */
		columns?: readonly Column<T>[];
		/** The body, when it is not a table. Receives the same rows to render. */
		content?: Snippet<[readonly T[]]>;
		caption: string;
		row_key: (row: T) => string | number;
		empty: { title: string; description: string };
		page: PagePosition & { total: number };
		search_value: string;
		/** What the search field invites. Defaults to the component's own wording. */
		search_placeholder?: string;
		on_search: (term: string) => void;
		on_reset: () => void;
		on_page_change: (next: PagePosition) => void;
		filters?: Snippet;
		actions?: Snippet<[T]>;
		/** Page sizes to offer. `[]` fixes the size and hides the control. */
		sizes?: readonly number[];
		/**
		 * Composed content for one column, keyed by its `key`.
		 *
		 * A table's columns are data, but one cell sometimes needs a chip beside its
		 * text. Rather than adding a column shape per case, the page supplies a
		 * snippet and this attaches it to the column it names.
		 */
		cell?: Snippet<[T]>;
		/**
		 * The column the `cell` snippet renders into.
		 *
		 * A table's composed cell is almost always its first content column, but not
		 * always the one called `name`: the products list composes a model with its
		 * thumbnail. Named rather than assumed so a page never has to rename a column
		 * to reach the snippet.
		 */
		cell_column?: string;
		/** The column that heads a stacked card; defaults to the first column. */
		lead_column?: string;
		/** Suppress the header row. */
		hide_header?: boolean;
		/** Make the whole row a click target. */
		on_row_click?: (row: T) => void;
		/** Marks a row as the current selection. */
		row_selected?: (row: T) => boolean;
		/** Minimum table width; pass `0` to let a narrow list fit its column. */
		min_width?: string;
	} = $props();

	/*
	 * Columns carrying the page's snippet.
	 *
	 * Pages call `{@render column.render(row)}`, so the snippet is attached here and
	 * DataTable stays unaware of who supplied it.
	 */
	const resolved = $derived(
		columns === undefined || cell === undefined
			? columns
			: columns.map((column): Column<T> =>
					column.key === cell_column ? { ...column, render: cell } : column
				)
	);

	const searchId = $props.id();

	/** Whether this page is re-reading itself, exactly as DataTable decides it. */
	const refreshing = $derived(is_same_route_refresh(navigating, currentPage.route.id));
	let searchVersion = $state(0);

	function reset(): void {
		// Discard the draft and cancel any pending search, even if the URL is already clear.
		searchVersion += 1;
		on_reset();
	}

	/*
	 * The toolstrip folds away on a phone.
	 *
	 * A 390px screen spent most of its first view on a search field and two selects
	 * before showing a single row, so the field is what the reader came for and the
	 * tools are what they came for next. On a wide screen they fit beside the rows
	 * and stay open. The state is the reader's: once they open it, it stays open
	 * across a filter navigation, and it survives a size change because it is plain
	 * DOM state rather than a media query.
	 */
	let strip = $state<HTMLDivElement | null>(null);
	let expanded = $state(false);

	/**
	 * What is narrowing the list right now, counted off the rendered fields.
	 *
	 * A folded toolstrip must not hide an active filter: a list that is quietly
	 * filtered reads as a list with missing rows. Counting what a page actually
	 * drew means the number cannot drift from its filters.
	 */
	let activeFilters = $state(0);

	function count(): number {
		const fields = strip?.querySelectorAll<HTMLInputElement | HTMLSelectElement>(
			'input:not([type="hidden"]), select'
		);
		return fields === undefined ? 0 : [...fields].filter((field) => field.value !== '').length;
	}

	/*
	 * Typing and picking fire the count at once; a filter the URL applied on load
	 * does not, because `Select` and `SearchInput` write their own element. Those
	 * land a frame later, so the count is read then rather than from an event that
	 * never came.
	 */
	$effect(() => {
		void rows;
		void search_value;
		const frame = requestAnimationFrame(() => (activeFilters = count()));
		return () => cancelAnimationFrame(frame);
	});

	$effect(() => {
		const element = strip;
		if (element === null) {
			return;
		}
		const recount = (): void => {
			activeFilters = count();
		};
		element.addEventListener('input', recount);
		element.addEventListener('change', recount);
		return () => {
			element.removeEventListener('input', recount);
			element.removeEventListener('change', recount);
		};
	});
</script>

<DataCard>
	{#snippet toolbar()}
		<div class="flex flex-col gap-3" bind:this={strip}>
			<button
				type="button"
				aria-expanded={expanded}
				aria-controls="{searchId}-tools"
				class="tool-toggle whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2
					focus-visible:outline-focus active:translate-y-px control-hover:text-ink"
				onclick={() => (expanded = !expanded)}
			>
				<ListFilter size={15} strokeWidth={1.9} aria-hidden="true" />
				<span class="min-w-0 truncate">
					{#if expanded}
						Hide filters
					{:else if activeFilters > 0}
						Filters
						<span class="text-muted">· {activeFilters} active</span>
					{:else}
						Filters
					{/if}
				</span>
				<ChevronDown
					size={15}
					strokeWidth={2}
					aria-hidden="true"
					class="ml-auto shrink-0 transition-transform duration-150 motion-reduce:transition-none
						{expanded ? 'rotate-180' : ''}"
				/>
			</button>

			<div
				id="{searchId}-tools"
				class="tool-strip {expanded ? 'expanded' : ''} flex flex-wrap items-end gap-3"
			>
				<div class="min-w-[14rem] flex-1">
					{#key searchVersion}
						<SearchInput
							id={searchId}
							name="name_contains"
							label="Search"
							value={search_value}
							placeholder={search_placeholder ?? 'Type something'}
							{on_search}
						/>
					{/key}
				</div>
				{@render filters?.()}
				<div class="tool-reset">
					<Button variant="secondary" size="sm" onclick={reset}>
						<RotateCcw size={14} strokeWidth={2} />
						Reset
					</Button>
				</div>
			</div>
		</div>
	{/snippet}

	{#if content}
		<!--
			A body that is not a table still re-reads itself, so it gets the same
			refresh veil the table body draws — without one, filtering the catalog
			looked like a click that did nothing until the rows arrived.
		-->
		<div class="relative">
			<UpdatingOverlay active={refreshing} />
			{#if rows.length === 0}
				<StateMessage title={empty.title} description={empty.description} />
			{:else}
				{@render content(rows)}
			{/if}
		</div>
	{:else if resolved}
		<DataTable
			{rows}
			columns={resolved}
			{caption}
			{row_key}
			{empty}
			{actions}
			{hide_header}
			{on_row_click}
			{row_selected}
			{min_width}
			{lead_column}
		/>
	{/if}

	{#snippet footer()}
		{#if page.total > 0}
			<Pagination
				limit={page.limit}
				offset={page.offset}
				total={page.total}
				on_change={on_page_change}
				{sizes}
			/>
		{/if}
	{/snippet}
</DataCard>

<style>
	/*
	 * Folded away where the tools fit beside the rows; the media query below is the
	 * only thing that brings it back. A `display` utility here would lose to this
	 * block's specificity, so there is one rule and not two.
	 */
	/*
	 * A disclosure reads as text, not as a field.
	 *
	 * It has no box and no underline: it is a label with a chevron on the far right,
	 * and the toolbar's own hairline is what separates it from the rows. Anything
	 * with a border here looks like the inputs it reveals, which it is not.
	 */
	.tool-toggle {
		display: none;
		height: var(--control-sm);
		align-items: center;
		gap: 0.5rem;
		padding-inline: 0;
		border: 0;
		background: transparent;
		color: var(--p-ink-soft);
		font-size: 0.8125rem;
		text-align: left;
	}

	@media (max-width: 39.999rem) {
		.tool-toggle {
			display: inline-flex;
			width: 100%;
		}

		.tool-reset {
			flex: 1;
		}

		/* A folded sheet is removed from the paint and from the tab order alike. */
		.tool-strip {
			display: none;
		}

		.tool-strip.expanded {
			display: flex;
		}
	}
</style>
