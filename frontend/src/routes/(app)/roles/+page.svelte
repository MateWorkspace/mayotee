<script lang="ts">
	/**
	 * Roles.
	 *
	 * Two halves: the role list on the left, which is the same table convention the
	 * Users page uses, and the permission matrix on the right — every catalog action
	 * grouped by the resource it acts on, one toggle per grant. The matrix is the
	 * signature object: the thing this screen exists to change.
	 *
	 * The catalog arrives grouped, labelled, and ordered by Mayotee. Nothing here
	 * decides what a resource is called or where it sits in the list; a client-side
	 * ordering would be a second, drifting opinion.
	 */
	import { goto, invalidateAll } from '$app/navigation';
	import { enhance } from '$app/forms';
	import { page as currentPage } from '$app/state';
	import { Check, Eye, Pencil, Plus, Trash2, X } from 'lucide-svelte';
	import PageHeader from '#lib/components/ui/PageHeader.svelte';
	import { breadcrumb_for } from '#lib/utils/nav';
	import Badge from '#lib/components/ui/Badge.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Field from '#lib/components/ui/Field.svelte';
	import Modal from '#lib/components/dialog/Modal.svelte';
	import PaginatedTable from '#lib/components/pagination/PaginatedTable.svelte';
	import RowActions from '#lib/components/pagination/RowActions.svelte';
	import StateMessage from '#lib/components/ui/StateMessage.svelte';
	import type { Action, Column } from '#lib/components/pagination/types';
	import { toasts } from '#lib/stores/toast.svelte';
	import { build_query, format_date } from '#lib/utils/format';
	import { list_href } from '#lib/utils/nav';
	import { has_permissions } from '#lib/utils/permissions';
	import { description, role_name, role_slug } from '#lib/utils/validation';
	import type { RoleResponse } from '#lib/server/domain/contracts/api/admin/role';
	import type { ActionData, PageData } from './$types';

	let { data, form }: { data: PageData; form: ActionData } = $props();

	const trail = breadcrumb_for('/roles', 'Roles');

	const params = $derived(currentPage.url.searchParams);
	const rows = $derived(data.roles.data);
	const page = $derived(data.roles.page);
	const search_value = $derived(params.get('name_contains') ?? '');

	const canCreate = $derived(has_permissions(data.session, ['role:create']));
	const canUpdate = $derived(has_permissions(data.session, ['role:update']));
	const canDelete = $derived(has_permissions(data.session, ['role:delete']));
	const canGrant = $derived(has_permissions(data.session, ['role:grant']));

	const granted = $derived(new Set(data.grants ?? []));
	const catalogPermissions = $derived(
		data.catalog?.data.flatMap((group) => group.permissions) ?? []
	);
	const grantedCount = $derived(
		catalogPermissions.filter((permission) => granted.has(permission.slug)).length
	);

	const selected_role = $derived(
		data.selected === null ? null : (rows.find((role) => role.id === data.selected) ?? null)
	);

	let creating = $state(false);
	let editing = $state<RoleResponse | null>(null);
	let viewing = $state<RoleResponse | null>(null);
	let deleting = $state<RoleResponse | null>(null);
	let busy = $state(false);

	/**
	 * Raise a toast for each action result.
	 *
	 * Keyed on the form object itself, so this runs once per submission rather than
	 * once per read — and it covers the permission toggles, whose failures would
	 * otherwise look like a click that did nothing.
	 */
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

	/** Update the filter and pagination in the URL. */
	function apply(next: Record<string, string | undefined>, { reset = true } = {}): void {
		void goto(
			list_href(
				'/(app)/roles',
				build_query({
					name_contains: search_value || undefined,
					selected: data.selected ?? undefined,
					...next
				})
			),
			{ replace: true, reset }
		);
	}

	function reset(): void {
		// Keep the selection: resetting a search should not close the matrix.
		void goto(list_href('/(app)/roles', build_query({ selected: data.selected ?? undefined })), {
			replace: true
		});
	}

	function select_role(id: number | null): void {
		void goto(
			list_href(
				'/(app)/roles',
				build_query({
					selected: id ?? undefined,
					name_contains: search_value || undefined,
					offset: page.offset === 0 ? undefined : String(page.offset)
				})
			),
			{ replace: true }
		);
	}

	// One column, and no header: a list of names beside their actions explains
	// itself, and a header row would cost height for nothing. The actions are not a
	// column — the table appends their own cell — so listing them here would draw a
	// labelled, empty field beside every row once the list stacks into cards.
	const columns: Column<RoleResponse>[] = [{ key: 'name', header: 'Name' }];

	function actionsFor(role: RoleResponse): Action[] {
		const list: Action[] = [{ label: 'View details', icon: Eye, on_click: () => (viewing = role) }];
		if (canUpdate) {
			list.push({ label: 'Edit role', icon: Pencil, on_click: () => (editing = role) });
		}
		// The API refuses to delete the default role: a fallback always has to exist.
		if (canDelete && !role.is_default) {
			list.push({
				label: 'Delete role',
				icon: Trash2,
				tone: 'danger',
				on_click: () => (deleting = role)
			});
		}
		return list;
	}

	/** Submit through an enhanced action, then settle the modal. */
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
	<title>Roles · Mayotee</title>
</svelte:head>

<PageHeader
	breadcrumbs={trail}
	title="Roles"
	description="What each role may do, and the grants that decide it."
>
	{#snippet actions()}
		{#if canCreate}
			<Button variant="primary" onclick={() => (creating = true)}>
				<Plus size={16} strokeWidth={2} />
				New role
			</Button>
		{/if}
	{/snippet}
</PageHeader>

<!--
	The two columns are independent panels, not a split of one row. Grid items
	stretch to the tallest sibling by default, which would hand the three-row list
	the matrix's height as empty card. `items-start` keeps each at its own size.

	Stacked on a phone the implicit column would size to the matrix's own content,
	which a wide chip list makes 520px inside a 356px page; `minmax(0, 1fr)` holds
	the column to the screen and lets the chips wrap inside it.
-->
<div
	class="grid grid-cols-[minmax(0,1fr)] items-start gap-6 xl:grid-cols-[minmax(0,26rem)_minmax(0,1fr)]"
>
	<PaginatedTable
		{rows}
		{columns}
		{page}
		caption="Roles"
		row_key={(role: RoleResponse) => role.id}
		sizes={[]}
		hide_header
		on_row_click={(role: RoleResponse) => select_role(role.id === data.selected ? null : role.id)}
		row_selected={(role: RoleResponse) => role.id === data.selected}
		min_width="0"
		empty={{
			title: 'No roles match',
			description: 'Try a different name, or reset the search.'
		}}
		{search_value}
		on_search={(term: string) =>
			apply({ name_contains: term || undefined, offset: undefined }, { reset: false })}
		on_reset={reset}
		on_page_change={({ offset }: { limit: number; offset: number }) =>
			apply({ offset: offset === 0 ? undefined : String(offset) })}
	>
		{#snippet cell(role: RoleResponse)}
			<span class="flex min-w-0 items-center gap-2">
				<span class="min-w-0 truncate text-[0.8125rem] font-medium text-ink">{role.name}</span>
				{#if role.is_default}
					<Badge tone="accent">Default</Badge>
				{/if}
			</span>
		{/snippet}

		{#snippet actions(role: RoleResponse)}
			<RowActions actions={actionsFor(role)} />
		{/snippet}
	</PaginatedTable>

	<section
		class="min-w-0 rounded-[var(--radius-card)] border border-line bg-raised shadow-card
			{selected_role === null ? 'flex flex-col self-stretch' : ''}"
		aria-labelledby="matrix-heading"
	>
		{#if selected_role === null}
			<div class="flex flex-1 flex-col items-center justify-center px-5 py-14 text-center">
				<p class="text-sm font-medium text-ink">Select a role</p>
				<p class="mt-1 text-[0.8125rem] text-muted">
					Pick a role on the left to see and change what it may do.
				</p>
			</div>
		{:else}
			<div
				class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-3.5"
			>
				<div class="min-w-0">
					<h2 id="matrix-heading" class="matrix-heading text-sm font-medium text-ink">
						{selected_role.name}
					</h2>
					<p class="truncate text-[0.75rem] text-muted">
						{selected_role.description || selected_role.slug}
					</p>
				</div>

				<Badge tone="neutral">{grantedCount} of {catalogPermissions.length}</Badge>
			</div>

			{#if data.catalog === null}
				<StateMessage
					title="The permission catalog is not readable"
					description="Listing permissions needs the permission:list grant, which this role does not hold."
				/>
			{:else if data.catalog.data.length === 0}
				<StateMessage
					title="No permissions exist"
					description="The installation has no permission rows, so there is nothing to grant."
				/>
			{:else}
				<div class="divide-y divide-line">
					{#each data.catalog.data as group (group.resource)}
						<div class="px-5 py-4">
							<h3 class="mb-3 text-[0.8125rem] font-medium text-ink">{group.label}</h3>

							<ul class="flex flex-wrap gap-1.5">
								{#each group.permissions as permission (permission.id)}
									{@const isGranted = granted.has(permission.slug)}
									<li>
										{#if canGrant}
											<form
												method="POST"
												action="?/grant"
												use:enhance={() => {
													busy = true;
													return async ({ update }) => {
														try {
															await update({ reset: false, navigate: false });
														} finally {
															busy = false;
														}
													};
												}}
											>
												<input type="hidden" name="role_id" value={selected_role.id} />
												<input type="hidden" name="permission_id" value={permission.id} />
												<input type="hidden" name="grant" value={isGranted ? 'false' : 'true'} />

												<button
													type="submit"
													disabled={busy}
													aria-pressed={isGranted}
													title={isGranted
														? `Disable ${permission.slug}`
														: `Enable ${permission.slug}`}
													class="permission-chip
														{isGranted
														? 'border-brand/40 bg-accent-soft text-ink control-hover:border-danger/50 control-hover:text-danger'
														: 'border-line-strong bg-raised text-muted control-hover:border-accent control-hover:bg-hover control-hover:text-ink'}"
												>
													{#if isGranted}
														<Check size={12} strokeWidth={2.5} />
													{:else}
														<X size={12} strokeWidth={2.5} />
													{/if}
													<span>{permission.action}</span>
												</button>
											</form>
										{:else}
											<span
												class="permission-chip focus-visible:outline-2 focus-visible:outline-offset-2
													focus-visible:outline-focus active:translate-y-px
													{isGranted ? 'border-brand/40 bg-accent-soft text-ink' : 'border-line bg-sunken text-muted'}"
											>
												<span>{permission.action}</span>
											</span>
										{/if}
									</li>
								{/each}
							</ul>
						</div>
					{/each}
				</div>
			{/if}
		{/if}
	</section>
</div>

<!-- Create -->
<Modal open={creating} title="New role" size="md" onclose={() => (creating = false)}>
	<!--
		Mounted only while open. `Field` remembers what was typed and whether a
		message was shown, so leaving the form mounted would reopen it already red.
	-->
	{#if creating}
		<form
			id="create-role"
			method="POST"
			action="?/create"
			use:enhance={() => submit(() => (creating = false))}
			class="grid gap-4"
		>
			<Field
				id="create-role-name"
				label="Name"
				name="name"
				required
				validate={role_name}
				hint="3-100 characters"
				disabled={busy}
			/>
			<Field
				id="create-role-slug"
				label="Slug"
				name="slug"
				required
				validate={role_slug}
				hint="Lowercase words joined by single dashes"
				disabled={busy}
			/>
			<Field
				id="create-role-description"
				label="Description"
				name="description"
				validate={description}
				hint="Optional."
				disabled={busy}
			/>
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (creating = false)}>Cancel</Button>
		<Button variant="primary" type="submit" form="create-role" disabled={busy}>
			{busy ? 'Creating…' : 'Create role'}
		</Button>
	{/snippet}
</Modal>

<!-- Detail -->
<Modal open={viewing !== null} title="Role details" size="md" onclose={() => (viewing = null)}>
	{#if viewing}
		<dl
			class="detail-list grid grid-cols-[minmax(0,1fr)] text-[0.8125rem] sm:grid-cols-[max-content_minmax(0,1fr)]"
		>
			<dt class="text-muted">Name</dt>
			<dd class="text-ink">{viewing.name}</dd>

			<dt class="text-muted">Slug</dt>
			<dd class="font-mono text-[0.75rem] text-ink-soft">{viewing.slug}</dd>

			<dt class="text-muted">Description</dt>
			<dd class="text-ink-soft">{viewing.description === '' ? 'None' : viewing.description}</dd>

			<dt class="text-muted">Default</dt>
			<dd>
				{#if viewing.is_default}
					<Badge tone="accent">Default</Badge>
				{:else}
					<Badge tone="neutral">Not default</Badge>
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

<!-- Edit -->
<Modal open={editing !== null} title="Edit role" size="md" onclose={() => (editing = null)}>
	{#if editing}
		<form
			id="edit-role"
			method="POST"
			action="?/update"
			use:enhance={() => submit(() => (editing = null))}
			class="grid gap-4"
		>
			<input type="hidden" name="id" value={editing.id} />

			<Field
				id="edit-role-name"
				label="Name"
				name="name"
				value={editing.name}
				required
				validate={role_name}
				hint="3-100 characters"
				disabled={busy}
			/>
			<Field
				id="edit-role-description"
				label="Description"
				name="description"
				value={editing.description}
				validate={description}
				hint="Optional."
				disabled={busy}
			/>
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (editing = null)}>Cancel</Button>
		<Button variant="primary" type="submit" form="edit-role" disabled={busy}>
			{busy ? 'Saving…' : 'Save changes'}
		</Button>
	{/snippet}
</Modal>

<!-- Delete -->
<Modal open={deleting !== null} title="Delete role" size="sm" onclose={() => (deleting = null)}>
	{#if deleting}
		<p class="text-[0.8125rem] text-ink-soft">
			Delete <span class="font-medium text-ink">{deleting.name}</span>? Its permission grants go
			with it, and any user holding this role must be moved first.
		</p>

		<form
			id="delete-role"
			method="POST"
			action="?/delete"
			use:enhance={() => submit(() => (deleting = null))}
		>
			<input type="hidden" name="id" value={deleting.id} />
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (deleting = null)}>Cancel</Button>
		<Button variant="danger" type="submit" form="delete-role" disabled={busy}>
			{busy ? 'Deleting…' : 'Delete role'}
		</Button>
	{/snippet}
</Modal>

<style>
	/* A role name is user data and can be one long unbroken word. */
	.matrix-heading {
		min-width: 0;
		overflow-wrap: break-word;
	}

	/*
	 * One permission grant, as a chip that never wraps inside itself.
	 *
	 * A grant reads as one action, so it stays on one line: when the row is full
	 * the chip moves down to the next one. The bug this replaces was the matrix
	 * taking its width from a 40-chip list, so the phone scrolled sideways and the
	 * right-hand grants were cut off; now the grant list wraps and the card holds
	 * the screen.
	 */
	.permission-chip {
		display: inline-flex;
		min-height: 1.75rem;
		align-items: center;
		align-self: start;
		gap: 0.375rem;
		padding: 0.25rem 0.5rem;
		border: 1px solid transparent;
		border-radius: var(--radius-control);
		font-size: 0.75rem;
		line-height: 1.35;
		white-space: nowrap;
		transition:
			background-color 150ms,
			border-color 150ms,
			color 150ms;
	}

	.permission-chip > :global(svg) {
		flex-shrink: 0;
	}

	.permission-chip:active:not(:disabled) {
		transform: translateY(1px);
	}

	.permission-chip:disabled {
		cursor: not-allowed;
		pointer-events: none;
		opacity: 0.5;
	}
</style>
