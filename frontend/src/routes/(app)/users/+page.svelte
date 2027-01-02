<script lang="ts">
	/**
	 * Users.
	 *
	 * A table with a debounced search and two selects above it. Create, edit, and
	 * detail are modals over a blurred page; delete is a confirmation, because it
	 * takes the credentials and API keys with it.
	 */
	import { goto, invalidateAll } from '$app/navigation';
	import { enhance } from '$app/forms';
	import { page as currentPage } from '$app/state';
	import { Eye, Lock, Pencil, Plus, Trash2 } from 'lucide-svelte';
	import PageHeader from '#lib/components/ui/PageHeader.svelte';
	import { breadcrumb_for } from '#lib/utils/nav';
	import Badge from '#lib/components/ui/Badge.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Field from '#lib/components/ui/Field.svelte';
	import Modal from '#lib/components/dialog/Modal.svelte';
	import PaginatedTable from '#lib/components/pagination/PaginatedTable.svelte';
	import RowActions from '#lib/components/pagination/RowActions.svelte';
	import Select from '#lib/components/ui/Select.svelte';
	import type { Action, Column } from '#lib/components/pagination/types';
	import { toasts } from '#lib/stores/toast.svelte';
	import { build_query, format_date, is_suspended } from '#lib/utils/format';
	import { bio, password, user_name, username } from '#lib/utils/validation';
	import { list_href } from '#lib/utils/nav';
	import { has_permissions } from '#lib/utils/permissions';
	import type { UserViewResponse } from '#lib/server/domain/contracts/api/admin/user';
	import type { ActionData, PageData } from './$types';

	let { data, form }: { data: PageData; form: ActionData } = $props();

	const trail = breadcrumb_for('/users', 'Users');

	const params = $derived(currentPage.url.searchParams);
	const rows = $derived(data.users.data);
	const page = $derived(data.users.page);

	const canCreate = $derived(has_permissions(data.session, ['user:create']));
	const canUpdate = $derived(has_permissions(data.session, ['user:update']));
	const canResetPassword = $derived(has_permissions(data.session, ['user:reset_password']));
	const canDelete = $derived(has_permissions(data.session, ['user:delete']));

	const search_value = $derived(params.get('search') ?? '');
	const roleValue = $derived(params.get('role_id') ?? '');
	const activeValue = $derived(params.get('is_active') ?? '');

	let creating = $state(false);
	let editing = $state<UserViewResponse | null>(null);
	let viewing = $state<UserViewResponse | null>(null);
	let resettingPassword = $state<UserViewResponse | null>(null);
	let deleting = $state<UserViewResponse | null>(null);
	let busy = $state(false);

	/*
	 * Raise a toast for each action result.
	 *
	 * Keyed on the form object itself rather than its fields: Svelte gives a new
	 * object per action response, so this runs once per submission and not once per
	 * read of the toast store.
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

	const role_name = (id: number): string =>
		data.roles.find((role) => role.id === id)?.name ?? `Role ${id}`;

	/** Update the filters and pagination in the URL. */
	function apply(next: Record<string, string | undefined>, { reset = true } = {}): void {
		void goto(
			list_href(
				'/(app)/users',
				build_query({
					search: search_value || undefined,
					role_id: roleValue || undefined,
					is_active: activeValue || undefined,
					limit: String(page.limit),
					...next
				})
			),
			{ replace: true, reset }
		);
	}

	function reset(): void {
		void goto(list_href('/(app)/users'), { replace: true });
	}

	const columns: Column<UserViewResponse>[] = [
		{ key: 'name', header: 'Name', cell: (user) => user.name },
		{ key: 'role', header: 'Role', cell: (user) => role_name(user.role_id) },
		{
			key: 'status',
			header: 'Status',
			// The same chip the detail view uses, so a status never reads two ways.
			badge: (user) =>
				is_suspended(user.suspended_until)
					? { tone: 'warn', label: `Suspended to ${format_date(user.suspended_until)}` }
					: user.is_active
						? { tone: 'success', label: 'Active' }
						: { tone: 'neutral', label: 'Inactive' }
		},
		{ key: 'created', header: 'Created', cell: (user) => format_date(user.audit.created_at) }
	];

	function actionsFor(user: UserViewResponse): Action[] {
		const list: Action[] = [{ label: 'View details', icon: Eye, on_click: () => (viewing = user) }];
		if (canUpdate) {
			list.push({ label: 'Edit user', icon: Pencil, on_click: () => (editing = user) });
		}
		if (canResetPassword) {
			list.push({
				label: 'Change password',
				icon: Lock,
				on_click: () => (resettingPassword = user)
			});
		}
		if (canDelete) {
			list.push({
				label: 'Delete user',
				icon: Trash2,
				tone: 'danger',
				on_click: () => (deleting = user)
			});
		}
		return list;
	}

	/**
	 * Submit through an enhanced action, then settle the modal.
	 *
	 * `update()` applies the action's data first, so the toast effect above sees the
	 * result before the modal closes.
	 */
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
	<title>Users · Mayotee</title>
</svelte:head>

<PageHeader
	breadcrumbs={trail}
	title="Users"
	description="Accounts, their role, and whether they can sign in."
>
	{#snippet actions()}
		{#if canCreate}
			<Button variant="primary" onclick={() => (creating = true)}>
				<Plus size={16} strokeWidth={2} />
				New user
			</Button>
		{/if}
	{/snippet}
</PageHeader>

<PaginatedTable
	{rows}
	{columns}
	{page}
	caption="Users"
	row_key={(user: UserViewResponse) => user.id}
	empty={{
		title: 'No users match those filters',
		description: 'Try a different search term, role, or status, or reset the filters.'
	}}
	on_row_click={(user: UserViewResponse) => (viewing = user)}
	lead_column="name"
	{search_value}
	on_search={(term: string) =>
		apply({ search: term || undefined, offset: undefined }, { reset: false })}
	on_reset={reset}
	on_page_change={({ limit, offset }: { limit: number; offset: number }) =>
		apply({ limit: String(limit), offset: offset === 0 ? undefined : String(offset) })}
>
	{#snippet filters()}
		<div class="w-[11rem]">
			<Select
				id="filter-role"
				label="Role"
				value={roleValue}
				size="sm"
				on_change={(value: string) => apply({ role_id: value || undefined, offset: undefined })}
			>
				<option value="">Any role</option>
				{#each data.roles as role (role.id)}
					<option value={role.id}>{role.name}</option>
				{/each}
			</Select>
		</div>

		<div class="w-[9rem]">
			<Select
				id="filter-status"
				label="Status"
				value={activeValue}
				size="sm"
				on_change={(value: string) => apply({ is_active: value || undefined, offset: undefined })}
			>
				<option value="">Any</option>
				<option value="true">Active</option>
				<option value="false">Inactive</option>
			</Select>
		</div>
	{/snippet}

	{#snippet actions(user: UserViewResponse)}
		<RowActions actions={actionsFor(user)} />
	{/snippet}
</PaginatedTable>

<!-- Create -->
<Modal open={creating} title="New user" size="md" onclose={() => (creating = false)}>
	<!--
		Mounted only while open. `Field` remembers what was typed and whether a
		message was shown, so leaving the form mounted would reopen it already red.
	-->
	{#if creating}
		<form
			id="create-user"
			method="POST"
			action="?/create"
			use:enhance={() => submit(() => (creating = false))}
			class="grid gap-4 sm:grid-cols-2"
		>
			<Field
				id="create-name"
				label="Name"
				name="name"
				required
				validate={user_name}
				disabled={busy}
			/>
			<Field
				id="create-username"
				label="Username"
				name="username"
				autocomplete="off"
				required
				validate={username}
				disabled={busy}
			/>
			<Select id="create-role" name="role_id" label="Role" required value={data.roles[0]?.id ?? ''}>
				{#each data.roles as role (role.id)}
					<option value={role.id}>{role.name}</option>
				{/each}
			</Select>

			<Select id="create-status" name="is_active" label="Status" value="true">
				<option value="true">Active</option>
				<option value="false">Inactive</option>
			</Select>

			<div class="sm:col-span-2">
				<Field
					id="create-password"
					label="Password"
					name="password"
					type="password"
					autocomplete="new-password"
					required
					validate={password}
					hint="8-72 characters, contains upper and lower case, a digit, and a symbol"
					disabled={busy}
				/>
			</div>

			<div class="sm:col-span-2">
				<Field
					id="create-bio"
					label="Bio"
					name="bio"
					multiline
					validate={bio}
					hint="Optional."
					disabled={busy}
				/>
			</div>
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (creating = false)}>Cancel</Button>
		<Button variant="primary" type="submit" form="create-user" disabled={busy}>
			{busy ? 'Creating…' : 'Create user'}
		</Button>
	{/snippet}
</Modal>

<!-- Detail -->
<Modal open={viewing !== null} title="User details" size="md" onclose={() => (viewing = null)}>
	{#if viewing}
		<dl
			class="detail-list grid grid-cols-[minmax(0,1fr)] text-[0.8125rem] sm:grid-cols-[max-content_minmax(0,1fr)]"
		>
			<dt class="text-muted">Name</dt>
			<dd class="text-ink">{viewing.name}</dd>

			<dt class="text-muted">Role</dt>
			<dd class="text-ink-soft">{role_name(viewing.role_id)}</dd>

			<dt class="text-muted">Status</dt>
			<dd>
				{#if is_suspended(viewing.suspended_until)}
					<Badge tone="warn">Suspended to {format_date(viewing.suspended_until)}</Badge>
				{:else if viewing.is_active}
					<Badge tone="success">Active</Badge>
				{:else}
					<Badge tone="neutral">Inactive</Badge>
				{/if}
			</dd>

			<dt class="text-muted">Username</dt>
			<dd class="text-ink">{viewing.username ?? 'None'}</dd>

			<dt class="text-muted">Email</dt>
			<dd class="text-ink">{viewing.email ?? 'None'}</dd>

			<dt class="text-muted">Bio</dt>
			<dd class="text-ink-soft">{viewing.bio === '' ? 'None' : viewing.bio}</dd>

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
<Modal open={editing !== null} title="Edit user" size="md" onclose={() => (editing = null)}>
	{#if editing}
		<form
			id="edit-user"
			method="POST"
			action="?/update"
			use:enhance={() => submit(() => (editing = null))}
			class="grid gap-4 sm:grid-cols-2"
		>
			<input type="hidden" name="id" value={editing.id} />

			<Field
				id="edit-name"
				label="Name"
				name="name"
				value={editing.name}
				required
				validate={user_name}
				disabled={busy}
			/>

			<Select
				id="edit-role"
				name="role_id"
				label="Role"
				required
				value={editing.role_id}
				disabled={busy}
			>
				{#each data.roles as role (role.id)}
					<option value={role.id}>{role.name}</option>
				{/each}
			</Select>

			<Select
				id="edit-status"
				name="is_active"
				label="Status"
				value={editing.is_active ? 'true' : 'false'}
				disabled={busy}
			>
				<option value="true">Active</option>
				<option value="false">Inactive</option>
			</Select>

			<div class="sm:col-span-2">
				<Field
					id="edit-bio"
					label="Bio"
					name="bio"
					value={editing.bio}
					multiline
					validate={bio}
					disabled={busy}
				/>
			</div>
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (editing = null)}>Cancel</Button>
		<Button variant="primary" type="submit" form="edit-user" disabled={busy}>
			{busy ? 'Saving…' : 'Save changes'}
		</Button>
	{/snippet}
</Modal>

<Modal
	open={resettingPassword !== null}
	title={resettingPassword ? `Change password for ${resettingPassword.name}` : 'Change password'}
	size="sm"
	onclose={() => (resettingPassword = null)}
>
	{#if resettingPassword}
		<form
			id="reset-user-password"
			method="POST"
			action="?/resetPassword"
			use:enhance={() => submit(() => (resettingPassword = null))}
			class="grid gap-4"
		>
			<input type="hidden" name="id" value={resettingPassword.id} />
			<Field
				label="New Password"
				name="new_password"
				type="password"
				autocomplete="new-password"
				required
				validate={password}
				hint="8-72 characters, contains upper and lower case, a digit, and a symbol"
				disabled={busy}
			/>
			<Field
				label="Repeat New Password"
				name="confirmation"
				type="password"
				autocomplete="new-password"
				required
				disabled={busy}
			/>
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (resettingPassword = null)}>Cancel</Button>
		<Button variant="primary" type="submit" form="reset-user-password" disabled={busy}>
			{busy ? 'Changing…' : 'Change password'}
		</Button>
	{/snippet}
</Modal>

<!-- Delete: a confirmation, because it takes the credentials with it. -->
<Modal open={deleting !== null} title="Delete user" size="sm" onclose={() => (deleting = null)}>
	{#if deleting}
		<p class="text-[0.8125rem] leading-6 text-ink-soft">
			Delete <strong class="text-ink">{deleting.name}</strong>? Their credentials and API keys are
			removed with them, and this cannot be undone.
		</p>

		<form
			id="delete-user"
			method="POST"
			action="?/delete"
			use:enhance={() => submit(() => (deleting = null))}
		>
			<input type="hidden" name="id" value={deleting.id} />
		</form>
	{/if}

	{#snippet footer()}
		<Button variant="quiet" onclick={() => (deleting = null)}>Cancel</Button>
		<Button variant="danger" type="submit" form="delete-user" disabled={busy}>
			{busy ? 'Deleting…' : 'Delete user'}
		</Button>
	{/snippet}
</Modal>
