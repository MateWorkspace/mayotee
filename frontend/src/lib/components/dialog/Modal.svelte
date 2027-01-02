<script lang="ts">
	/**
	 * A dialog over a blurred page.
	 *
	 * Built on the native `<dialog>`, which brings the focus trap, Escape, and the
	 * inert background for free. A hand-rolled overlay has to re-implement all
	 * three, and usually gets at least one wrong.
	 */
	import { onDestroy } from 'svelte';
	import { X } from 'lucide-svelte';
	import type { Snippet } from 'svelte';

	interface ModalProps {
		open: boolean;
		title: string;
		/** Set for a wide form; the default suits a confirmation or a short record. */
		size?: 'sm' | 'md' | 'lg';
		onclose: () => void;
		children: Snippet;
		footer?: Snippet;
	}

	let { open, title, size = 'md', onclose, children, footer }: ModalProps = $props();

	let dialog = $state<HTMLDialogElement | null>(null);

	// showModal/close is the only correct way to drive a native dialog; the `open`
	// attribute alone leaves the page interactive behind it.
	$effect(() => {
		if (dialog === null) {
			return;
		}
		if (open && !dialog.open) {
			dialog.showModal();
		} else if (!open && dialog.open) {
			dialog.close();
		}
	});

	const WIDTHS = { sm: 'max-w-[26rem]', md: 'max-w-[34rem]', lg: 'max-w-[48rem]' };

	// A dialog removed from the DOM mid-open would leave the page locked.
	onDestroy(() => {
		if (dialog?.open) {
			dialog.close();
		}
	});
</script>

<dialog
	bind:this={dialog}
	{onclose}
	oncancel={(event) => {
		event.preventDefault();
		onclose();
	}}
	class="modal {WIDTHS[size]}"
>
	<div class="flex items-center justify-between gap-4 border-b border-line px-5 py-4">
		<h2 class="min-w-0 text-sm font-semibold text-ink">{title}</h2>
		<button
			type="button"
			aria-label="Close"
			class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-[var(--radius-control)]
				text-muted transition-colors duration-150 hover:bg-hover hover:text-ink
				focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
			onclick={onclose}
		>
			<X size={16} strokeWidth={2} />
		</button>
	</div>

	<div class="max-h-[70dvh] overflow-y-auto px-5 py-5">
		{@render children()}
	</div>

	{#if footer}
		<div class="flex items-center justify-end gap-2 border-t border-line px-5 py-3.5">
			{@render footer()}
		</div>
	{/if}
</dialog>

<style>
	.modal {
		/*
		 * Tailwind's preflight zeroes margin on every element, which strips the
		 * `margin: auto` a native dialog relies on to centre itself.
		 */
		margin: auto;
		padding: 0;
		border: 1px solid var(--p-line);
		border-radius: var(--radius-card);
		background: var(--p-raised);
		color: var(--p-ink);
		width: calc(100% - 2rem);
		box-shadow: var(--p-shadow);
	}

	.modal::backdrop {
		background: var(--p-scrim);
		backdrop-filter: blur(3px);
	}

	/* The backdrop is decoration; a reader with reduced motion still gets the tint. */
	@media (prefers-reduced-motion: reduce) {
		.modal::backdrop {
			backdrop-filter: none;
		}
	}
</style>
