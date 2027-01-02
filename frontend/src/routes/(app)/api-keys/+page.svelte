<script lang="ts">
	/**
	 * API keys across every user.
	 *
	 * One list, searched by the key's label or its owner's name. The raw key is
	 * never shown here: only the preview stored by the API. The actions are the
	 * three an administrator needs — inspect, switch on or off, and delete.
	 */
	import { goto, invalidateAll } from '$app/navigation';
	import { enhance } from '$app/forms';
	import { page as currentPage } from '$app/state';
	import { Eye, Power, Trash2 } from 'lucide-svelte';
	import PageHeader from '#lib/components/ui/PageHeader.svelte';
	import Badge from '#lib/components/ui/Badge.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Modal from '#lib/components/dialog/Modal.svelte';
	import PaginatedTable from '#lib/components/pagination/PaginatedTable.svelte';
	import RowActions from '#lib/components/pagination/RowActions.svelte';
	import type { Action, Column } from '#lib/components/pagination/types';
	import { toasts } from '#lib/stores/toast.svelte';
	import { build_query, format_date } from '#lib/utils/format';
	import { list_href, breadcrumb_for } from '#lib/utils/nav';
	import { has_permissions } from '#lib/utils/permissions';
	import type { ApiKeyResponse } from '#lib/server/domain/contracts/api/profile/api-key';
	import type { ActionData, PageData } from './$types';

	let { data, form }: { data: PageData; form: ActionData } = $props();

	const trail = breadcrumb_for('/api-keys', 'API keys');
	const params = $derived(currentPage.url.searchParams);
	const rows = $derived(data.keys.data);
	const page = $derived(data.keys.page);
	const search_value = $derived(params.get('name_contains') ?? '');

	const canUpdate = $derived(has_permissions(data.session, ['apikey:update']));
	const canDelete = $derived(has_permissions(data.session, ['apikey:delete']));

	let viewing = $state<ApiKeyResponse | null>(null);
	let toggling = $state<ApiKeyResponse | null>(null);
	let deleting = $state<ApiKeyResponse | null>(null);
	let busy = $state(false);

	let announced: ActionData = null;
	$effect(() => {
		if (form === null || form === announced) {
			return;
		}
		announced = form;
		if (form?.error) {
			toasts.error(form.error);
		} else if (form?.message) {
			toasts.success(form.message);
		}
	});

	function apply(next: Record<string, string | undefined>, { reset = true } = {}): void {
		void goto(
			list_href(
				'/(app)/api-keys',
				build_query({
					name_contains: search_value || undefined,
					limit: String(page.limit),
					...next
				})
			),
			{ replace: true, reset }
		);
	}

	function reset(): void {
		void goto(list_href('/(app)/api-keys'), { replace: true });
	}

	const columns: Column<ApiKeyResponse>[] = [
		{ key: 'user', header: 'User', cell: (key) => key.user_name },
		{ key: 'name', header: 'API key', cell: (key) => key.name },
		{
			key: 'status',
			header: 'Status',
			badge: (key) => ({
				tone: key.is_active ? 'success' : 'neutral',
				label: key.is_active ? 'Active' : 'Inactive'
			})
		},
		{ key: 'created', header: 'Created', cell: (key) => format_date(key.audit.created_at) }
	];

	function actionsFor(key: ApiKeyResponse): Action[] {
		const list: Action[] = [{ label: 'View details', icon: Eye, on_click: () => (viewing = key) }];
		if (canUpdate) {
			list.push({
				label: key.is_active ? 'Deactivate API key' : 'Activate API key',
				icon: Power,
				on_click: () => (toggling = key)
			});
		}
		if (canDelete) {
			list.push({
				label: 'Delete API key',
				icon: Trash2,
				tone: 'danger',
				on_click: () => (deleting = key)
			});
		}
		return list;
	}

	function submit(onDone: () => void) {
		busy = true;
		return async ({
			result,
			update
		}: {
			result: { type: string };
			update: () => Promise<void>;
		}) => {
			await update();
			busy = false;
			if (result.type === 'success') {
				onDone();
				await invalidateAll();
			}
		};
	}
</script>

<svelte:head>
	<title>API keys · Mayotee</title>
</svelte:head>

<PageHeader
	breadcrumbs={trail}
	title="API keys"
	description="Long-lived credentials across every account, and whether they may still authenticate."
/>

<PaginatedTable
	{rows}
	{columns}
	{page}
	caption="API keys"
	row_key={(key: ApiKeyResponse) => key.id}
	empty={{
		title: 'No API keys match',
		description: 'Try a different user or key name, or reset the search.'
	}}
	search_placeholder="User or key name"
	{search_value}
	on_search={(term: string) =>
		apply({ name_contains: term || undefined, offset: undefined }, { reset: false })}
	on_reset={reset}
	on_page_change={({ limit, offset }: { limit: number; offset: number }) =>
		apply({ limit: String(limit), offset: offset === 0 ? undefined : String(offset) })}
	on_row_click={(key: ApiKeyResponse) => (viewing = key)}
>
	{#snippet actions(key: ApiKeyResponse)}
		<RowActions actions={actionsFor(key)} />
	{/snippet}
</PaginatedTable>

<!-- Detail -->
<Modal open={viewing !== null} title="API key details" size="md" onclose={() => (viewing = null)}>
	{#if viewing}
		<dl
			class="detail-list grid grid-cols-[minmax(0,1fr)] text-[0.8125rem] sm:grid-cols-[max-content_minmax(0,1fr)]"
		>
			<dt class="text-muted">Owner</dt>
			<dd class="text-ink">{viewing.user_name}</dd>

			<dt class="text-muted">Name</dt>
			<dd class="text-ink">{viewing.name}</dd>

			<dt class="text-muted">Description</dt>
			<dd class="text-ink-soft">{viewing.description === '' ? 'None' : viewing.description}</dd>

			<dt class="text-muted">Key</dt>
			<dd class="font-mono text-[0.75rem] text-ink">{viewing.redacted}</dd>

			<dt class="text-muted">Status</dt>
			<dd>
				{#if viewing.is_active}
					<Badge tone="success">Active</Badge>
				{:else}
					<Badge tone="neutral">Inactive</Badge>
				{/if}
			</dd>

			<dt class="text-muted">Created</dt>
			<dd class="text-ink-soft">{format_date(viewing.audit.created_at)}</dd>

			<dt class="text-muted">Updated</dt>
			<dd class="text-ink-soft">{format_date(viewing.audit.updated_at)}</dd>
		</dl>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (viewing = null)}>Close</Button>
	{/snippet}
</Modal>

<!-- Activate or deactivate: reversible, so the dialog states the effect plainly. -->
<Modal
	open={toggling !== null}
	title={toggling?.is_active ? 'Deactivate API key' : 'Activate API key'}
	size="sm"
	onclose={() => (toggling = null)}
>
	{#if toggling}
		<form
			id="toggle-api-key"
			method="POST"
			action="?/setActive"
			use:enhance={() => submit(() => (toggling = null))}
		>
			<input type="hidden" name="id" value={toggling.id} />
			<input type="hidden" name="is_active" value={toggling.is_active ? 'false' : 'true'} />
		</form>
		<p class="text-[0.8125rem] leading-relaxed text-ink-soft">
			{#if toggling.is_active}
				<strong class="font-medium text-ink">{toggling.name}</strong> stops authenticating immediately.
				The key stays in the list, and you can activate it again later.
			{:else}
				<strong class="font-medium text-ink">{toggling.name}</strong> starts authenticating again with
				its existing secret.
			{/if}
		</p>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (toggling = null)}>Cancel</Button>
		<Button variant="primary" type="submit" form="toggle-api-key" disabled={busy}>
			{busy ? 'Saving…' : toggling?.is_active ? 'Deactivate' : 'Activate'}
		</Button>
	{/snippet}
</Modal>

<!-- Delete -->
<Modal open={deleting !== null} title="Delete API key" size="sm" onclose={() => (deleting = null)}>
	{#if deleting}
		<form
			id="delete-api-key"
			method="POST"
			action="?/delete"
			use:enhance={() => submit(() => (deleting = null))}
		>
			<input type="hidden" name="id" value={deleting.id} />
		</form>
		<p class="text-[0.8125rem] leading-relaxed text-ink-soft">
			Deleting <strong class="font-medium text-ink">{deleting.name}</strong> cannot be undone. Any integration
			still sending it will start receiving an authentication error.
		</p>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (deleting = null)}>Cancel</Button>
		<Button variant="danger" type="submit" form="delete-api-key" disabled={busy}>
			{busy ? 'Deleting…' : 'Delete key'}
		</Button>
	{/snippet}
</Modal>
