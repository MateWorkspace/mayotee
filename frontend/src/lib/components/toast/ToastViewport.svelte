<script lang="ts">
	/**
	 * The toast stack.
	 *
	 * Top-centre, like nadi: over the page but out of the way of the control the
	 * reader just used. The container ignores pointer events so the page stays
	 * clickable; each toast re-enables them for its own dismiss button.
	 *
	 * **A plain `z-index` cannot put a toast above a modal.** A `<dialog>` opened
	 * with `showModal()` is promoted to the browser's top layer, which paints above
	 * every stacking context in the document — so a toast at `z-[100]` renders
	 * behind the dialog and its blurred backdrop, which is exactly where a message
	 * about that dialog is least readable.
	 *
	 * So this viewport declares itself a popover and shows itself, putting it in the
	 * same layer. The layer paints in the order things entered it, which is why the
	 * popover is re-shown whenever a toast arrives or a dialog opens: a dialog that
	 * entered after the previous toast must not end up above the new one. `manual`
	 * keeps it out of light-dismiss, so clicking the page or pressing Escape still
	 * belongs to the dialog.
	 */
	import { tick } from 'svelte';
	import Toast from './Toast.svelte';
	import { toasts } from '#lib/stores/toast.svelte';

	let viewport = $state<HTMLDivElement | null>(null);

	/**
	 * Put the layer back on top of everything.
	 *
	 * The top layer paints in entry order, so a dialog opened after the last toast
	 * sits above it. Re-entering moves this to the end; `showPopover` on an
	 * already-open popover does nothing, hence the hide first.
	 */
	async function raise(): Promise<void> {
		await tick();

		if (viewport === null) {
			return;
		}

		if (viewport.matches(':popover-open')) {
			viewport.hidePopover();
		}
		viewport.showPopover();
	}

	// A new toast is the obvious trigger.
	$effect(() => {
		if (toasts.items.length === 0) {
			if (viewport?.matches(':popover-open')) {
				viewport.hidePopover();
			}
			return;
		}

		void raise();
	});

	/*
	 * A dialog opening is the other one, and it does not touch the toast list: a
	 * modal opens over the stack and the layer has to re-enter regardless. Watching
	 * for one in the DOM keeps this independent of which happened first.
	 */
	$effect(() => {
		if (typeof MutationObserver === 'undefined') {
			return;
		}

		const observer = new MutationObserver(() => {
			if (toasts.items.length === 0) {
				return;
			}
			if ([...document.querySelectorAll('dialog')].some((dialog) => dialog.open)) {
				void raise();
			}
		});

		observer.observe(document.body, {
			childList: true,
			subtree: true,
			attributes: true,
			attributeFilter: ['open']
		});

		return () => observer.disconnect();
	});
</script>

<div
	bind:this={viewport}
	popover="manual"
	class="toast-layer pointer-events-none fixed inset-x-0 top-0 flex flex-col items-center gap-2.5 px-4 pt-4"
	role="region"
	aria-label="Notifications"
>
	{#each toasts.items as toast (toast.id)}
		<Toast {toast} />
	{/each}
</div>

<style>
	/*
	 * A popover carries user-agent styling — a border, a canvas background, and a
	 * centred box — which this needs none of. Only the fixed top-centre placement
	 * from the class above is kept.
	 */
	.toast-layer {
		margin: 0;
		width: 100%;
		height: auto;
		max-width: none;
		max-height: none;
		border: 0;
		padding: 0.5rem 1rem 0;
		background: transparent;
		overflow: visible;
		color: inherit;
	}

	/* The layer is present even with nothing in it; it must not cast a shadow. */
	.toast-layer::backdrop {
		background: transparent;
	}
</style>
