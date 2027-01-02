<script lang="ts">
	import { enhance } from '$app/forms';
	import { resolve } from '$app/paths';
	import Button from '#lib/components/ui/Button.svelte';
	import Field from '#lib/components/ui/Field.svelte';
	import AuthShell from '../_components/AuthShell.svelte';
	import PasswordField from '#lib/components/ui/PasswordField.svelte';
	import type { ActionData, PageData } from './$types';

	let { data, form }: { data: PageData; form: ActionData } = $props();
	let username = $state(form?.username ?? '');
	let password = $state('');
	let busy = $state(false);
	const error = $derived(form?.error ?? null);
</script>

<svelte:head><title>Sign in · Mayotee</title></svelte:head>

<AuthShell title="Welcome" subtitle="Sign in with your account.">
	{#if data.reset}
		<p
			class="mb-4 rounded-[var(--radius-control)] border border-success/30 bg-success-soft px-3 py-2 text-[0.8125rem] text-success"
			role="status"
		>
			Your password has been changed. Sign in with the new password.
		</p>
	{/if}
	{#if error}
		<p
			class="mb-4 rounded-[var(--radius-control)] border border-danger/30 bg-danger-soft px-3 py-2 text-[0.8125rem] text-danger"
			role="alert"
		>
			{error}
		</p>
	{/if}
	<form
		method="POST"
		use:enhance={() => {
			busy = true;
			return async ({ update }) => {
				await update({ reset: false });
				busy = false;
			};
		}}
		class="flex flex-col gap-4"
	>
		{#if data.from}<input type="hidden" name="from" value={data.from} />{/if}
		<Field
			label="Username, email, or phone"
			name="username"
			value={username}
			autocomplete="username"
			on_input={(value: string) => (username = value)}
			disabled={busy}
		/>
		<PasswordField
			id="sign-in-password"
			label="Password"
			name="password"
			value={password}
			autocomplete="current-password"
			on_input={(value: string) => (password = value)}
			disabled={busy}
		/>
		<Button variant="primary" type="submit" disabled={busy}>
			{busy ? 'Signing in…' : 'Sign in'}
		</Button>
	</form>
	{#snippet footer()}
		<a
			href={resolve('/(auth)/forgot-password')}
			class="font-medium text-accent transition-colors duration-150 hover:text-brand focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
		>
			I forgot my password
		</a>
	{/snippet}
</AuthShell>
