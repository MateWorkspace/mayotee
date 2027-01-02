<script lang="ts">
	/**
	 * One toast.
	 *
	 * The lifetime timer lives here rather than in the viewport: a row that owns its
	 * own countdown cannot re-trigger a list-level effect when it removes itself,
	 * which is a loop that reads and writes the same state.
	 */
	import { onMount } from 'svelte';
	import { Check, X } from 'lucide-svelte';
	import { toasts, TOAST_DURATION_MS, TOAST_EXIT_MS, type Toast } from '#lib/stores/toast.svelte';

	let { toast }: { toast: Toast } = $props();

	let leaving = $state(false);
	let lifeTimer: ReturnType<typeof setTimeout> | null = null;
	let exitTimer: ReturnType<typeof setTimeout> | null = null;

	function dismiss(): void {
		if (leaving) {
			return;
		}
		if (lifeTimer !== null) {
			clearTimeout(lifeTimer);
			lifeTimer = null;
		}

		leaving = true;
		exitTimer = setTimeout(() => {
			toasts.remove(toast.id);
		}, TOAST_EXIT_MS);
	}

	onMount(() => {
		lifeTimer = setTimeout(dismiss, TOAST_DURATION_MS);
		return () => {
			if (lifeTimer !== null) {
				clearTimeout(lifeTimer);
			}
			if (exitTimer !== null) {
				clearTimeout(exitTimer);
			}
		};
	});

	const success = $derived(toast.tone === 'success');
</script>

<article
	role={success ? 'status' : 'alert'}
	class="toast pointer-events-auto flex w-full max-w-[28rem] items-center gap-3 rounded-[var(--radius-card)]
		border border-line bg-raised px-3.5 py-3 shadow-card
		{leaving ? 'toast--leaving' : ''}"
>
	<span
		class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full
			{success ? 'bg-success-soft text-success' : 'bg-danger-soft text-danger'}"
		aria-hidden="true"
	>
		{#if success}
			<Check size={15} strokeWidth={3} />
		{:else}
			<X size={15} strokeWidth={3} />
		{/if}
	</span>

	<p class="min-w-0 flex-1 text-[0.8125rem] leading-5 break-words text-ink">{toast.message}</p>

	<button
		type="button"
		aria-label="Dismiss notification"
		class="pointer-events-auto flex h-7 w-7 shrink-0 items-center justify-center rounded-full
			text-muted transition-colors duration-150 hover:bg-hover hover:text-ink
			focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
		onclick={dismiss}
	>
		<X size={14} strokeWidth={2} />
	</button>
</article>

<style>
	.toast {
		opacity: 1;
		transform: translateY(0);
		transition:
			opacity 220ms ease,
			transform 220ms cubic-bezier(0.22, 1, 0.36, 1);
	}

	/* A new row slides in from above without a JavaScript animation. */
	@starting-style {
		.toast {
			opacity: 0;
			transform: translateY(-14px);
		}
	}

	.toast--leaving {
		opacity: 0;
		transform: translateY(-14px);
	}

	@media (prefers-reduced-motion: reduce) {
		.toast {
			transition: none;
		}

		@starting-style {
			.toast {
				opacity: 1;
				transform: none;
			}
		}

		.toast--leaving {
			opacity: 0;
			transform: none;
		}
	}
</style>
