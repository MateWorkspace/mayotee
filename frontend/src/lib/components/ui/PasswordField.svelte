<script lang="ts">
	import { Eye, EyeOff } from 'lucide-svelte';
	import Field from '#lib/components/ui/Field.svelte';

	let {
		id,
		label,
		name,
		value = '',
		autocomplete = 'current-password',
		disabled = false,
		validate,
		on_input
	}: {
		id: string;
		label: string;
		name: string;
		value?: string;
		autocomplete?: 'current-password' | 'new-password';
		disabled?: boolean;
		validate?: (value: string) => string | null;
		on_input?: (value: string) => void;
	} = $props();

	let reveal = $state(false);
</script>

<div class="relative">
	<Field
		{id}
		{label}
		{name}
		type={reveal ? 'text' : 'password'}
		{value}
		{autocomplete}
		{disabled}
		{validate}
		{on_input}
	/>

	<button
		type="button"
		class="absolute top-7 right-1 inline-flex h-8 w-8 items-center justify-center
			rounded-[var(--radius-control)] whitespace-nowrap text-muted transition-colors duration-150
			hover:bg-hover hover:text-ink
			focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus active:translate-y-px"
		aria-label={reveal ? 'Hide password' : 'Show password'}
		aria-pressed={reveal}
		onclick={() => (reveal = !reveal)}
	>
		{#if reveal}
			<EyeOff size={16} strokeWidth={1.9} />
		{:else}
			<Eye size={16} strokeWidth={1.9} />
		{/if}
	</button>
</div>
