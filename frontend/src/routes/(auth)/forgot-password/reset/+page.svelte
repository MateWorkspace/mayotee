<script lang="ts">
	import { enhance } from '$app/forms';
	import { resolve } from '$app/paths';
	import Button from '#lib/components/ui/Button.svelte';
	import AuthShell from '../../_components/AuthShell.svelte';
	import PasswordField from '#lib/components/ui/PasswordField.svelte';
	import { password as passwordRule } from '#lib/utils/validation';
	import type { ActionData, PageData } from './$types';

	let { data, form }: { data: PageData; form: ActionData } = $props();
	let busy = $state(false);
	const error = $derived(form?.error ?? null);
</script>

<svelte:head><title>Choose a new password · Mayotee</title></svelte:head>

<AuthShell
	title="Choose a new password"
	subtitle={`The reset code for ${data.email_hint} is verified.`}
>
	{#if error}<p
			class="mb-4 rounded-[var(--radius-control)] border border-danger/30 bg-danger-soft px-3 py-2 text-[0.8125rem] text-danger"
			role="alert"
		>
			{error}
		</p>{/if}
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
		<PasswordField
			id="reset-new-password"
			label="New password"
			name="new_password"
			autocomplete="new-password"
			validate={passwordRule}
			disabled={busy}
		/>
		<PasswordField
			id="reset-confirm-password"
			label="Repeat new password"
			name="confirmation"
			autocomplete="new-password"
			disabled={busy}
		/>
		<Button variant="primary" type="submit" disabled={busy}>
			{busy ? 'Saving…' : 'Set new password'}
		</Button>
	</form>
	<p class="mt-5 text-center text-[0.8125rem] text-muted">
		<a
			href={resolve('/(auth)/forgot-password')}
			class="font-medium text-accent transition-colors duration-150 hover:text-brand"
		>
			Start again
		</a>
	</p>
</AuthShell>
