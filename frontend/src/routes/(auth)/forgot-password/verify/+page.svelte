<script lang="ts">
	import { enhance } from '$app/forms';
	import { resolve } from '$app/paths';
	import Button from '#lib/components/ui/Button.svelte';
	import Field from '#lib/components/ui/Field.svelte';
	import AuthShell from '../../_components/AuthShell.svelte';
	import { otp as otpRule } from '#lib/utils/validation';
	import type { ActionData, PageData } from './$types';

	let { data, form }: { data: PageData; form: ActionData } = $props();
	let busy = $state(false);
	let clock_now = $state(Date.now());
	const challenge = $derived(form?.challenge ?? data.challenge);
	const error = $derived(form?.error ?? null);
	const resend_remaining = $derived(
		Math.max(0, Math.ceil((challenge.resend_at - clock_now) / 1000))
	);
	const expires_remaining = $derived(
		Math.max(0, Math.ceil((Date.parse(challenge.expires_at) - clock_now) / 1000))
	);
	$effect(() => {
		const timer = setInterval(() => (clock_now = Date.now()), 1000);
		return () => clearInterval(timer);
	});
	function clock(seconds: number): string {
		return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
	}
</script>

<svelte:head><title>Reset code · Mayotee</title></svelte:head>

<AuthShell
	title="Enter the reset code"
	subtitle={`We sent a 6-digit code to ${challenge.email_hint}.`}
>
	{#if error}<p
			class="mb-4 rounded-[var(--radius-control)] border border-danger/30 bg-danger-soft px-3 py-2 text-[0.8125rem] text-danger"
			role="alert"
		>
			{error}
		</p>{/if}
	<form
		id="verify-reset"
		method="POST"
		action="?/verify"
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
			id="password-reset-code"
			label="Reset code"
			name="otp"
			autocomplete="one-time-code"
			validate={otpRule}
			disabled={busy}
		/>
		<div class="text-[0.8125rem] leading-relaxed text-muted">
			{#if expires_remaining > 0}Code expires in {clock(expires_remaining)}.{:else}This code has
				expired.{/if}
			Didn't receive the email?
			<button
				type="submit"
				form="resend-reset"
				disabled={resend_remaining > 0 || busy}
				class="font-medium text-accent transition-colors duration-150 hover:text-brand disabled:pointer-events-none disabled:opacity-50"
			>
				Resend the code
			</button>
		</div>
		<Button variant="primary" type="submit" disabled={busy || expires_remaining === 0}>
			{busy ? 'Checking…' : 'Continue'}
		</Button>
	</form>
	<form
		id="resend-reset"
		method="POST"
		action="?/resend"
		use:enhance={() => {
			busy = true;
			return async ({ update }) => {
				await update({ reset: false });
				busy = false;
			};
		}}
		hidden
	></form>
	<p class="mt-5 text-center text-[0.8125rem] text-muted">
		<a
			href={resolve('/(auth)/forgot-password')}
			class="font-medium text-accent transition-colors duration-150 hover:text-brand"
		>
			Start again
		</a>
	</p>
</AuthShell>
