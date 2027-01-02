<script lang="ts">
	/**
	 * A native select with a chevron that sits where we put it.
	 *
	 * Shape matters as much as behaviour here: this renders **one** wrapper, exactly
	 * like `Field`, because a grid places one child per cell. Emitting the label as
	 * a sibling of the control would consume two cells and push every following
	 * field into the wrong column.
	 *
	 * `appearance: none` removes the platform arrow, which is the one that sticks to
	 * the box's edge and cannot be inset; the chevron below is ours.
	 */
	import { ChevronDown } from 'lucide-svelte';
	import type { Snippet } from 'svelte';

	interface SelectProps {
		/** Used to associate the visible label with the control. */
		id?: string;
		name?: string;
		/** The selected value, owned by the caller. */
		value?: string | number;
		label?: string;
		required?: boolean;
		disabled?: boolean;
		/** Compact control for a table toolbar. */
		size?: 'sm' | 'md';
		hint?: string;
		on_change?: (value: string) => void;
		children: Snippet;
	}

	let {
		id,
		name,
		value = '',
		label,
		required = false,
		disabled = false,
		size = 'md',
		hint,
		on_change,
		children
	}: SelectProps = $props();

	const HEIGHT = { sm: 'control-sm', md: 'control-md' };

	/*
	 * A label takes the size of the control it names.
	 *
	 * A compact select is a table toolbar's, and it sits on the same row as the
	 * search field, so the two labels have to read alike. A full-size select is a
	 * form's, and it sits beside a `Field`, whose label is the other one. Keying
	 * the label off the size keeps both pairs matched without a second prop.
	 */
	const LABELS = {
		sm: 'text-[0.75rem] font-medium text-muted',
		md: 'text-[0.8125rem] font-medium text-ink-soft'
	};

	let element = $state<HTMLSelectElement | null>(null);
	const describedBy = $derived(hint ? `${id ?? name}-hint` : undefined);

	/*
	 * Apply the caller's value to the DOM element directly.
	 *
	 * A `<select>` owns its own selection. An `value` attribute is applied before a
	 * re-rendered option list exists, so the browser falls back to the first option
	 * and the filter appears to reset. Assigning `element.value` after the options
	 * are in place is the only reliable way, and it runs on every change of `value`
	 * because the effect reads it.
	 */
	$effect(() => {
		const wanted = String(value);
		if (element !== null && element.value !== wanted) {
			element.value = wanted;
		}
	});
</script>

<div class="flex flex-col gap-1.5">
	{#if label}
		<label for={id} class={LABELS[size]}>
			{label}
			{#if required}
				<span class="text-danger" aria-hidden="true">*</span>
			{/if}
		</label>
	{/if}

	<span class="relative inline-flex w-full items-center">
		<select
			bind:this={element}
			{id}
			{name}
			{disabled}
			{required}
			onchange={(event) => on_change?.(event.currentTarget.value)}
			aria-required={required ? 'true' : undefined}
			aria-describedby={describedBy}
			class="w-full cursor-pointer appearance-none rounded-[var(--radius-control)]
				border border-line-strong bg-raised pr-10 pl-3 text-[0.8125rem] text-ink
				transition-colors duration-150 hover:border-accent
				focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus
				disabled:cursor-not-allowed disabled:bg-sunken disabled:opacity-60
				{HEIGHT[size]}"
		>
			{@render children()}
		</select>

		<ChevronDown
			size={15}
			strokeWidth={1.9}
			aria-hidden="true"
			class="pointer-events-none absolute right-3 text-muted"
		/>
	</span>

	{#if hint}
		<!-- The same line `Field` draws under an input, and only when it has one. -->
		<div class="min-h-[1lh] leading-[1.35]">
			<p id="{id ?? name}-hint" class="text-[0.8125rem] text-muted">{hint}</p>
		</div>
	{/if}
</div>
