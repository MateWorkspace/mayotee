<script lang="ts">
	import { enhance } from '$app/forms';
	import { resolve } from '$app/paths';
	import Button from '#lib/components/ui/Button.svelte';
	import Field from '#lib/components/ui/Field.svelte';
	import AuthShell from '../_components/AuthShell.svelte';
	import type { ActionData } from './$types';

	let { form }: { form: ActionData } = $props();
	let identifier = $state(form?.identifier ?? '');
	let busy = $state(false);
	const error = $derived(form?.error ?? null);
</script>

<svelte:head><title>Forgot password · Mayotee</title></svelte:head>

<AuthShell
	title="Reset your password"
	subtitle="Enter your username or email. We'll send a code to the verified email on the account."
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
		<Field
			label="Username or email"
			name="identifier"
			value={identifier}
			autocomplete="username"
			on_input={(value: string) => (identifier = value)}
			disabled={busy}
		/>
		<Button variant="primary" type="submit" disabled={busy}>
			{busy ? 'Sending…' : 'Send reset code'}
		</Button>
	</form>
	<p class="mt-5 text-center text-[0.8125rem] text-muted">
		<a
			href={resolve('/(auth)/sign-in')}
			class="font-medium text-accent transition-colors duration-150 hover:text-brand"
		>
			Back to sign in
		</a>
	</p>
</AuthShell>
