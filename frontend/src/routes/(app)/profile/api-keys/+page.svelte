<script lang="ts">
	/**
	 * My API keys.
	 *
	 * Three facts per key — its label, the preview the API keeps, and whether it
	 * still authenticates. The secret itself is shown exactly once, when it is
	 * created; there is no edit or rotate control because a leaked key has to be
	 * replaced by a new one.
	 */
	import { goto, invalidateAll } from '$app/navigation';
	import { enhance } from '$app/forms';
	import { Copy, Eye, Power, Trash2 } from 'lucide-svelte';
	import PageHeader from '#lib/components/ui/PageHeader.svelte';
	import Badge from '#lib/components/ui/Badge.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import DataCard from '#lib/components/pagination/DataCard.svelte';
	import Field from '#lib/components/ui/Field.svelte';
	import Modal from '#lib/components/dialog/Modal.svelte';
	import DataTable from '#lib/components/pagination/DataTable.svelte';
	import Pagination from '#lib/components/pagination/Pagination.svelte';
	import RowActions from '#lib/components/pagination/RowActions.svelte';
	import type { Action, Column } from '#lib/components/pagination/types';
	import { toasts } from '#lib/stores/toast.svelte';
	import { build_query, format_date } from '#lib/utils/format';
	import { breadcrumb_for, list_href } from '#lib/utils/nav';
	import { api_key_name, description as descriptionRule } from '#lib/utils/validation';
	import type { ApiKeyResponse } from '#lib/server/domain/contracts/api/profile/api-key';
	import type { ActionData, PageData } from './$types';

	let { data, form }: { data: PageData; form: ActionData } = $props();

	const trail = [...breadcrumb_for('/profile', 'My account'), { label: 'API keys' }];
	const rows = $derived(data.keys.data);
	const page = $derived(data.keys.page);

	let creating = $state(false);
	let viewing = $state<ApiKeyResponse | null>(null);
	let toggling = $state<ApiKeyResponse | null>(null);
	let deleting = $state<ApiKeyResponse | null>(null);
	let revealed = $state<string | null>(null);
	let busy = $state(false);
	let copied = $state(false);

	let announced: ActionData = null;
	$effect(() => {
		if (form === null || form === announced) {
			return;
		}
		announced = form;

		if (form?.error) {
			toasts.error(form.error);
			return;
		}
		if (form?.key) {
			revealed = form.key;
			return;
		}
		if (form?.message) {
			toasts.success(form.message);
		}
	});

	const columns: Column<ApiKeyResponse>[] = [
		{ key: 'name', header: 'API key', width: '14rem', cell: (key) => key.name },
		{
			key: 'description',
			header: 'Description',
			width: '18rem',
			cell: (key) => (key.description === '' ? '—' : key.description),
			truncate: true
		},
		{
			key: 'redacted',
			header: 'Key',
			width: '14rem',
			cell: (key) => key.redacted,
			mono: true
		},
		{
			key: 'status',
			header: 'Status',
			badge: (key) => ({
				tone: key.is_active ? 'success' : 'neutral',
				label: key.is_active ? 'Active' : 'Inactive'
			})
		},
		{
			key: 'created',
			header: 'Created',
			width: '8rem',
			cell: (key) => format_date(key.audit.created_at)
		}
	];

	function actionsFor(key: ApiKeyResponse): Action[] {
		return [
			{ label: 'View details', icon: Eye, on_click: () => (viewing = key) },
			{
				label: key.is_active ? 'Deactivate API key' : 'Activate API key',
				icon: Power,
				on_click: () => (toggling = key)
			},
			{
				label: 'Delete API key',
				icon: Trash2,
				tone: 'danger',
				on_click: () => (deleting = key)
			}
		];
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

	function pageChange({ limit, offset }: { limit: number; offset: number }): void {
		void goto(
			list_href(
				'/(app)/profile/api-keys',
				build_query({ limit: String(limit), offset: offset === 0 ? undefined : String(offset) })
			),
			{ replace: true }
		);
	}

	async function copyKey(): Promise<void> {
		if (revealed === null) {
			return;
		}
		try {
			await navigator.clipboard.writeText(revealed);
			copied = true;
			toasts.success('API key copied.');
		} catch {
			toasts.error('The key could not be copied. Select it and copy it manually.');
		}
	}

	function closeReveal(): void {
		revealed = null;
		copied = false;
	}
</script>

<svelte:head>
	<title>API keys · Mayotee</title>
</svelte:head>

<PageHeader
	breadcrumbs={trail}
	title="API keys"
	description="Long-lived credentials for scripts and integrations. Each key carries your current role."
>
	{#snippet actions()}
		<Button variant="primary" onclick={() => (creating = true)}>New API key</Button>
	{/snippet}
</PageHeader>

<DataCard>
	<DataTable
		{rows}
		{columns}
		caption="My API keys"
		row_key={(key: ApiKeyResponse) => key.id}
		min_width="52rem"
		on_row_click={(key: ApiKeyResponse) => (viewing = key)}
		empty={{
			title: 'No API keys yet',
			description: 'Create a key to let a script or integration act as your account.'
		}}
	>
		{#snippet actions(key: ApiKeyResponse)}
			<RowActions actions={actionsFor(key)} />
		{/snippet}
	</DataTable>

	{#snippet footer()}
		{#if page.total > 0}
			<Pagination
				limit={page.limit}
				offset={page.offset}
				total={page.total}
				on_change={pageChange}
			/>
		{/if}
	{/snippet}
</DataCard>

<!-- Detail -->
<Modal open={viewing !== null} title="API key details" size="md" onclose={() => (viewing = null)}>
	{#if viewing}
		<dl
			class="detail-list grid grid-cols-[minmax(0,1fr)] text-[0.8125rem] sm:grid-cols-[max-content_minmax(0,1fr)]"
		>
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

<!-- Create -->
<Modal open={creating} title="New API key" size="md" onclose={() => (creating = false)}>
	{#if creating}
		<form
			id="create-api-key"
			method="POST"
			action="?/create"
			use:enhance={() => submit(() => (creating = false))}
			class="grid gap-4"
		>
			<Field
				id="create-api-key-name"
				label="Name"
				name="name"
				required
				validate={api_key_name}
				hint="A label only you see, such as the integration it belongs to."
				disabled={busy}
			/>
			<Field
				id="create-api-key-description"
				label="Description"
				name="description"
				multiline
				rows={3}
				validate={descriptionRule}
				hint="Optional, at most 500 characters."
				disabled={busy}
			/>
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (creating = false)}>Cancel</Button>
		<Button variant="primary" type="submit" form="create-api-key" disabled={busy}>
			{busy ? 'Creating…' : 'Create key'}
		</Button>
	{/snippet}
</Modal>

<!-- Reveal the secret exactly once. -->
<Modal open={revealed !== null} title="Your new API key" size="md" onclose={closeReveal}>
	{#if revealed}
		<div class="grid gap-4">
			<p class="text-[0.8125rem] leading-relaxed text-ink-soft">
				Save the API key, it will not be shown anymore.
			</p>

			<div class="flex items-start gap-2">
				<code
					class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-line-strong bg-sunken px-3 py-2.5 font-mono text-[0.75rem] break-all text-ink"
				>
					{revealed}
				</code>
				<Button variant="secondary" onclick={() => void copyKey()}>
					<Copy size={15} strokeWidth={2} />
					{copied ? 'Copied' : 'Copy'}
				</Button>
			</div>
		</div>
	{/if}

	{#snippet footer()}
		<Button variant="primary" onclick={closeReveal}>I have copied it</Button>
	{/snippet}
</Modal>

<!-- Activate or deactivate. -->
<Modal
	open={toggling !== null}
	title={toggling?.is_active ? 'Deactivate API key' : 'Activate API key'}
	size="sm"
	onclose={() => (toggling = null)}
>
	{#if toggling}
		<form
			id="toggle-own-api-key"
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
				You can activate it again without changing the secret.
			{:else}
				<strong class="font-medium text-ink">{toggling.name}</strong> starts authenticating again with
				its existing secret.
			{/if}
		</p>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (toggling = null)}>Cancel</Button>
		<Button variant="primary" type="submit" form="toggle-own-api-key" disabled={busy}>
			{busy ? 'Saving…' : toggling?.is_active ? 'Deactivate' : 'Activate'}
		</Button>
	{/snippet}
</Modal>

<!-- Delete -->
<Modal open={deleting !== null} title="Delete API key" size="sm" onclose={() => (deleting = null)}>
	{#if deleting}
		<form
			id="delete-own-api-key"
			method="POST"
			action="?/delete"
			use:enhance={() => submit(() => (deleting = null))}
		>
			<input type="hidden" name="id" value={deleting.id} />
		</form>
		<p class="text-[0.8125rem] leading-relaxed text-ink-soft">
			Deleting <strong class="font-medium text-ink">{deleting.name}</strong> cannot be undone. Any integration
			using it will start receiving an authentication error.
		</p>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (deleting = null)}>Cancel</Button>
		<Button variant="danger" type="submit" form="delete-own-api-key" disabled={busy}>
			{busy ? 'Deleting…' : 'Delete key'}
		</Button>
	{/snippet}
</Modal>
