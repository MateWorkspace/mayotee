<script lang="ts">
	import { goto } from '$app/navigation';
	import { page as currentPage } from '$app/state';
	import PageHeader from '#lib/components/ui/PageHeader.svelte';
	import Modal from '#lib/components/dialog/Modal.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { breadcrumb_for } from '#lib/utils/nav';
	import PaginatedTable from '#lib/components/pagination/PaginatedTable.svelte';
	import type { Column } from '#lib/components/pagination/types';
	import { build_query, format_date } from '#lib/utils/format';
	import { list_href } from '#lib/utils/nav';
	import type { PermissionResponse } from '#lib/server/domain/contracts/api/admin/permission';
	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();

	const trail = breadcrumb_for('/permissions', 'Permissions');

	const { data: rows, page } = $derived(data.permissions);

	/** The permission whose detail is open. The catalogue is read-only, so nothing else. */
	let viewing = $state<PermissionResponse | null>(null);
	const search_value = $derived(currentPage.url.searchParams.get('name_contains') ?? '');

	function apply(
		{
			name = search_value,
			limit = page.limit,
			offset = 0
		}: {
			name?: string;
			limit?: number;
			offset?: number;
		},
		{ reset = true } = {}
	): void {
		void goto(
			list_href(
				'/(app)/permissions',
				build_query({ name_contains: name, limit, offset: offset === 0 ? undefined : offset })
			),
			{ replace: true, reset }
		);
	}

	function reset(): void {
		void goto(list_href('/(app)/permissions'), { replace: true });
	}

	/*
	 * A slug is an identifier in code, so it gets the mono face to read as one
	 * rather than as a sentence.
	 */
	const columns: Column<PermissionResponse>[] = [
		{ key: 'name', header: 'Name', cell: (permission) => permission.name },
		{
			key: 'slug',
			header: 'Slug',
			width: '14rem',
			cell: (permission) => permission.slug,
			mono: true
		},
		{
			key: 'description',
			header: 'Description',
			cell: (permission) => permission.description
		},
		{ key: 'created', header: 'Created', cell: (permission) => format_date(permission.created_at) }
	];
</script>

<svelte:head>
	<title>Permissions · Mayotee</title>
</svelte:head>

<PageHeader
	breadcrumbs={trail}
	title="Permissions"
	description="The authorization actions a role can hold."
/>

<PaginatedTable
	{rows}
	{columns}
	{page}
	caption="Permissions"
	row_key={(permission: PermissionResponse) => permission.id}
	empty={{
		title: 'No permissions match',
		description: 'Try a different name or slug, or reset the filter.'
	}}
	{search_value}
	search_placeholder="Name or slug"
	on_search={(name: string) => apply({ name }, { reset: false })}
	on_reset={reset}
	on_page_change={apply}
	on_row_click={(permission: PermissionResponse) => (viewing = permission)}
/>

<!-- Detail. A permission is immutable, so this only reports it. -->
<Modal
	open={viewing !== null}
	title="Permission details"
	size="md"
	onclose={() => (viewing = null)}
>
	{#if viewing}
		<dl
			class="detail-list grid grid-cols-[minmax(0,1fr)] text-[0.8125rem] sm:grid-cols-[max-content_minmax(0,1fr)]"
		>
			<dt class="text-muted">Slug</dt>
			<dd class="font-mono text-[0.75rem] text-ink">{viewing.slug}</dd>

			<dt class="text-muted">Name</dt>
			<dd class="text-ink">{viewing.name}</dd>

			<dt class="text-muted">Description</dt>
			<dd class="text-ink-soft">{viewing.description === '' ? 'None' : viewing.description}</dd>

			<dt class="text-muted">Created</dt>
			<dd class="text-ink-soft">{format_date(viewing.created_at)}</dd>
		</dl>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (viewing = null)}>Close</Button>
	{/snippet}
</Modal>
