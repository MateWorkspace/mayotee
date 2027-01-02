<script lang="ts">
	/**
	 * Primary, secondary, and quiet actions share one geometry so a form never
	 * shows two different button heights. Every state is defined; `transform` is
	 * the only animated property.
	 */
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes, HTMLAnchorAttributes } from 'svelte/elements';

	type Variant = 'primary' | 'secondary' | 'quiet' | 'danger';
	type Size = 'sm' | 'md';

	interface ButtonProps {
		variant?: Variant;
		size?: Size;
		type?: HTMLButtonAttributes['type'];
		disabled?: boolean;
		href?: string;
		/**
		 * The id of a form this button submits.
		 *
		 * Needed when the button sits outside the form — a modal footer, for
		 * instance — because a `type="submit"` button only submits the form it is
		 * inside, and there isn't one.
		 */
		form?: string;
		onclick?: (event: MouseEvent) => void;
		children: Snippet;
	}

	let {
		variant = 'secondary',
		size = 'md',
		type = 'button',
		disabled = false,
		href,
		form,
		onclick,
		children
	}: ButtonProps = $props();

	const BASE =
		'inline-flex items-center justify-center gap-2 rounded-[var(--radius-control)] ' +
		'font-medium whitespace-nowrap select-none ' +
		'transition-[background-color,border-color,color,transform] duration-150 ' +
		'active:translate-y-px disabled:pointer-events-none disabled:opacity-50';

	// Bound to the shared control scale, so a button and the select beside it match.
	const SIZES: Record<Size, string> = {
		sm: 'control-sm px-3 text-[0.8125rem]',
		md: 'control-md px-4 text-sm'
	};

	const VARIANTS: Record<Variant, string> = {
		primary:
			'bg-brand text-on-brand border border-brand control-hover:bg-brand-hover control-hover:border-brand-hover',
		secondary: 'bg-raised text-ink border border-line-strong control-hover:bg-hover',
		quiet:
			'bg-transparent text-ink-soft border border-transparent control-hover:bg-hover control-hover:text-ink',
		danger: 'bg-raised text-danger border border-danger/40 control-hover:bg-danger-soft'
	};

	const classes = $derived(`${BASE} ${SIZES[size]} ${VARIANTS[variant]}`);
</script>

{#if href}
	{@const target = href}
	<a
		href={target}
		class={classes}
		{...disabled
			? ({ 'aria-disabled': 'true', tabindex: -1 } satisfies Partial<HTMLAnchorAttributes>)
			: {}}
	>
		{@render children()}
	</a>
{:else}
	<button {type} {disabled} {form} class={classes} {onclick}>
		{@render children()}
	</button>
{/if}
