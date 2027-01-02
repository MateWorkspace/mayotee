<script lang="ts" generics="T">
	/**
	 * Column-driven table.
	 *
	 * The page supplies the columns and the cell renderers; this owns the frame —
	 * header styling, row rhythm, hover, the empty state, and the loading skeleton.
	 * A table per page would otherwise drift on all five.
	 *
	 * Below 40rem the rows are no longer a table to the eye: each row becomes a
	 * card in a downward list, the lead column heads it, and every other column is
	 * a labelled line. It is still a `<table>` in the accessibility tree, because
	 * display is a painting concern and the relationships between a row and its
	 * fields are not.
	 */
	import type { Snippet } from 'svelte';
	import { navigating, page } from '$app/state';
	import StateMessage from '../ui/StateMessage.svelte';
	import TableSkeleton from './TableSkeleton.svelte';
	import UpdatingOverlay from './UpdatingOverlay.svelte';
	import { is_same_route_refresh } from '#lib/utils/nav';

	import Badge from '../ui/Badge.svelte';
	import type { Column } from './types';

	interface DataTableProps {
		rows: readonly T[];
		columns: readonly Column<T>[];
		row_key: (row: T) => string | number;
		/** Describes the table for screen readers. */
		caption: string;
		loading?: boolean;
		empty?: { title: string; description: string };
		/** Rendered in the last column of each row, for row actions. */
		actions?: Snippet<[T]>;
		min_width?: string;
		/**
		 * The column that heads a row once a phone stacks it into a card.
		 *
		 * A wide table names its row with the first column and labels the rest, so
		 * the default is the first column's key. A page whose first column is an
		 * identifier — a slug that sits beside a readable name — names the column
		 * that actually reads as the row's title.
		 */
		lead_column?: string;
		/**
		 * Show the refresh veil when this page re-reads its own data.
		 *
		 * On by default so a filtered table cannot forget it. Turn it off for a
		 * table that is not driven by the URL, where a navigation would not be the
		 * thing that changed it.
		 */
		refresh_overlay?: boolean;
		/**
		 * Suppress the header row.
		 *
		 * For a table whose columns are self-evident in context — a narrow list of
		 * names beside their actions — a header repeating "Name / Actions" is noise
		 * that also costs a row of height. A stacked card labels its own fields, so
		 * it needs no head either.
		 */
		hide_header?: boolean;
		/**
		 * Make the whole row a click target.
		 *
		 * The row becomes the control rather than containing one: a narrow list's
		 * point is picking a row, so asking the pointer to find the name is a
		 * smaller target for no reason. Cells that hold their own controls — the
		 * action buttons — stop the click rather than inheriting the row's.
		 */
		on_row_click?: (row: T) => void;
		/** Marks the row as the current selection, for the accent surface. */
		row_selected?: (row: T) => boolean;
	}

	let {
		rows,
		columns,
		row_key,
		caption,
		loading = false,
		empty = { title: 'Nothing here yet', description: 'There is no data to show.' },
		actions,
		min_width = '42rem',
		lead_column,
		refresh_overlay = true,
		hide_header = false,
		on_row_click,
		row_selected
	}: DataTableProps = $props();

	/**
	 * Whether this page is re-reading itself, rather than leaving.
	 *
	 * A filter change navigates to the same route, so the rows on screen are stale
	 * but still the best thing to show until the new ones arrive. Leaving for
	 * another page is the opposite: those rows should stay uncovered, because the
	 * person is still reading them.
	 */
	const refreshing = $derived(refresh_overlay && is_same_route_refresh(navigating, page.route.id));

	const alignment = (align: Column<T>['align']): string =>
		align === 'right' ? 'text-right' : 'text-left';

	const leadKey = $derived(lead_column ?? columns[0]?.key);
</script>

<div class="relative">
	<UpdatingOverlay active={refreshing} />

	{#if loading}
		<TableSkeleton rows={6} columns={columns.length} />
	{:else if rows.length === 0}
		<StateMessage title={empty.title} description={empty.description} />
	{:else}
		<table
			class="data-table w-full border-collapse text-[0.8125rem]"
			style="--table-min: {min_width}"
		>
			<caption class="sr-only">{caption}</caption>

			{#if !hide_header}
				<thead>
					<tr class="border-b border-line text-[0.75rem] text-muted">
						{#each columns as column (column.key)}
							<th
								scope="col"
								class="px-5 py-2.5 font-medium {alignment(column.align)}"
								style={column.width ? `width: ${column.width}` : undefined}
							>
								{column.header}
							</th>
						{/each}
						{#if actions}
							<th scope="col" class="px-5 py-2.5">
								<span class="sr-only">Actions</span>
							</th>
						{/if}
					</tr>
				</thead>
			{/if}

			<tbody>
				{#each rows as row (row_key(row))}
					{@const isSelected = row_selected?.(row) ?? false}
					{@const isClickable = on_row_click !== undefined}
					<tr
						class="border-b border-line transition-colors duration-150 last:border-0
							{isClickable ? 'cursor-pointer' : ''}
							{isSelected ? 'bg-accent-soft' : 'control-hover:bg-hover'}"
						onclick={isClickable ? () => on_row_click?.(row) : undefined}
						onkeydown={isClickable
							? (event) => {
									// Keyboard parity for what is otherwise a mouse-only target.
									if (event.key === 'Enter' || event.key === ' ') {
										event.preventDefault();
										on_row_click?.(row);
									}
								}
							: undefined}
						tabindex={isClickable ? 0 : undefined}
						aria-selected={isClickable ? isSelected : undefined}
					>
						{#each columns as column (column.key)}
							{@const isLead = column.key === leadKey}
							<td
								class="px-5 py-3 {alignment(column.align)}"
								data-lead={isLead ? '' : undefined}
								data-field={isLead ? undefined : ''}
							>
								{#if !isLead && column.header !== ''}
									<!-- Only painting: the phone has no head row to read a cell against. -->
									<span class="cell-label">{column.header}</span>
								{/if}
								{#if column.render}
									{@render column.render(row)}
								{:else if column.badge}
									{@const chip = column.badge(row)}
									<Badge tone={chip.tone}>{chip.label}</Badge>
								{:else if column.cell && column.mono}
									<span class="font-mono text-[0.75rem] text-ink">{column.cell(row)}</span>
								{:else if column.cell && column.truncate}
									<!--
										A block element with `text-overflow` and a max-width, because a
										bare cell cannot clip: `overflow` does nothing on a table cell
										whose content decides its own size. The span carries the cap and
										the column then sizes to it, which is also why the cap is on this
										element and not only on the header's `width` hint — with auto
										layout a long value simply widens its column.
									-->
									<span
										class="block min-w-0 truncate"
										style:max-width={column.width ?? '16rem'}
										title={String(column.cell(row))}
									>
										{column.cell(row)}
									</span>
								{:else if column.cell}
									{column.cell(row)}
								{/if}
							</td>
						{/each}

						{#if actions}
							<!--
								Actions are controls in their own right: a press here must not
								also select the row, or one click would mean two things.
							-->
							<td
								class="px-5 py-3 text-right whitespace-nowrap"
								data-actions=""
								onclick={(event) => event.stopPropagation()}
								onkeydown={(event) => event.stopPropagation()}
							>
								{@render actions(row)}
							</td>
						{/if}
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}
</div>

<style>
	.data-table {
		min-width: var(--table-min);
	}

	/*
	 * The head row is the label on a wide table and dead weight on a stacked card,
	 * so it goes. Every field carries its own label below, so nothing is lost.
	 */
	.cell-label {
		display: none;
	}

	/*
	 * Under 40rem a row is a card: the lead column heads it, the actions sit beside
	 * that heading, and each remaining column is a label and a value on one line.
	 * `display` only — the elements, their order and their roles are unchanged.
	 */
	@media (max-width: 39.999rem) {
		.data-table {
			min-width: 0;
		}

		.data-table thead {
			display: none;
		}

		.data-table tbody {
			display: flex;
			flex-direction: column;
			gap: 0.75rem;
		}

		/*
		 * No `background` here on purpose. The row already carries `bg-accent-soft`
		 * when it is the current selection and `control-hover:bg-hover` otherwise,
		 * and a scoped rule would outrank both and paint over the selection. The
		 * card sits on the raised surface the container already draws.
		 */
		.data-table tr {
			display: grid;
			grid-template-columns: minmax(0, 1fr) auto;
			align-items: start;
			gap: 0.25rem 0.75rem;
			padding: 0.875rem 0.875rem 1rem;
			border: 1px solid var(--p-line);
			border-radius: var(--radius-card);
			box-shadow: var(--p-shadow);
		}

		/* `last:border-0` is a wide-table rule; a card carries its own edge. */
		.data-table tr:last-child {
			border-bottom: 1px solid var(--p-line);
		}

		.data-table td {
			padding: 0;
			text-align: left;
		}

		.data-table td[data-lead] {
			grid-column: 1;
			font-weight: 500;
			color: var(--p-ink);
			overflow-wrap: break-word;
			min-width: 0;
		}

		.data-table td[data-actions] {
			grid-column: 2;
			grid-row: 1;
			justify-self: end;
		}

		.data-table td[data-field] {
			grid-column: 1 / -1;
			display: grid;
			grid-template-columns: 6.5rem minmax(0, 1fr);
			/*
			 * `justify-items: start` is what keeps a chip a chip: a grid item stretches
			 * by default, so a status badge would fill the column that holds it.
			 */
			align-items: start;
			justify-items: start;
			gap: 0.375rem 0.75rem;
			padding-top: 0.375rem;
			min-width: 0;
			overflow-wrap: break-word;
		}

		.cell-label {
			display: block;
			color: var(--p-muted);
			font-size: 0.75rem;
			font-weight: 400;
		}

		/*
		 * A stacked cell's value starts its own row under its label.
		 *
		 * `min-width: 0` is what lets a one-line value clip: a grid item's automatic
		 * minimum is its content, so nowrap text otherwise pushes the card past the
		 * phone instead of ending in an ellipsis.
		 */
		.data-table td[data-field] > .truncate {
			grid-column: 2;
			/* Fill the value column: `justify-items: start` would otherwise let the
			   inline max-width win and push a long value past the card. */
			width: 100%;
			min-width: 0;
		}
	}
</style>
