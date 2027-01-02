<script lang="ts">
	/**
	 * Choose the area of a picture that is actually shown.
	 *
	 * The mask follows the slot the result lands in: round for an avatar, square
	 * for a catalog cover. The output is a square JPEG produced in the browser, so
	 * the upload stays small and the server never decodes an arbitrary image.
	 *
	 * `svelte-easy-crop` owns the interaction: drag translates, wheel and pinch zoom.
	 * A slider is offered beside it because a wheel is not discoverable and is the
	 * only pointer-free way to zoom.
	 */
	import Cropper from 'svelte-easy-crop';
	import type { OnCropCompleteEvent } from 'svelte-easy-crop';
	import { Minus, Plus } from 'lucide-svelte';

	let {
		src,
		on_select,
		ready,
		shape = 'round',
		output_size = 512
	}: {
		/** A local object URL for the picture being adjusted. */
		src: string;
		/** Receives the cropped square as a JPEG. */
		on_select: (blob: Blob) => void;
		/**
		 * What the review mask is drawn as.
		 *
		 * It matches the slot the result is shown in — a round avatar, a square
		 * catalog cover — so the corners that are kept are the corners the reader
		 * sees.
		 */
		shape?: 'round' | 'square';
		/** The square edge the browser produces, in pixels. */
		output_size?: number;
		/**
		 * Reports whether a crop is available and what confirming would do.
		 *
		 * The confirm button lives in the modal footer with every other step's, so
		 * this component owns the crop and the footer owns the decision. The caller
		 * holds the callback this hands over.
		 */
		ready?: (confirm: (() => void) | null) => void;
	} = $props();

	const MAX_SOURCE_BYTES = 5 * 1024 * 1024;

	let crop = $state({ x: 0, y: 0 });
	let zoom = $state(1);
	let area = $state<OnCropCompleteEvent['pixels'] | null>(null);
	let working = $state(false);
	let failure = $state<string | null>(null);

	/*
	 * Hand the footer a confirm action, or `null` while there is nothing to confirm.
	 *
	 * The button belongs in the dialog footer with every other step's, so this
	 * component publishes the action instead of drawing it — and re-publishes when
	 * the crop area or the working state changes, so the footer's disabled state
	 * follows.
	 */
	$effect(() => {
		const available = area !== null && !working;
		ready?.(available ? () => void produce() : null);
	});

	/**
	 * Draw the chosen square onto a canvas at the output size.
	 *
	 * Reading from the image element rather than re-decoding keeps the work to one
	 * draw. `area` is in source pixels, so the scale is exactly output ÷ area and the
	 * result is never upscaled from a thumbnail.
	 */
	async function produce(): Promise<void> {
		if (area === null || working) {
			return;
		}

		working = true;
		failure = null;

		try {
			const image = new Image();
			image.src = src;
			await image.decode();

			const canvas = document.createElement('canvas');
			canvas.width = output_size;
			canvas.height = output_size;
			const context = canvas.getContext('2d');
			if (context === null) {
				throw new Error('canvas');
			}

			// A JPEG has no alpha; filling first stops transparent corners going black.
			context.fillStyle = '#ffffff';
			context.fillRect(0, 0, output_size, output_size);
			context.drawImage(
				image,
				area.x,
				area.y,
				area.width,
				area.height,
				0,
				0,
				output_size,
				output_size
			);

			const blob = await new Promise<Blob | null>((resolve) =>
				canvas.toBlob(resolve, 'image/jpeg', 0.9)
			);
			if (blob === null) {
				throw new Error('encode');
			}
			if (blob.size > MAX_SOURCE_BYTES) {
				throw new Error('size');
			}

			on_select(blob);
		} catch (error) {
			failure =
				error instanceof Error && error.message === 'size'
					? 'That picture is too large once cropped. Try a smaller one.'
					: 'The picture could not be prepared. Try another.';
		} finally {
			working = false;
		}
	}
</script>

<div class="flex flex-col gap-4">
	<!--
		The cropper fills an absolutely-positioned box of its own, so it needs a
		positioned parent of a fixed height or it takes the whole page.
	-->
	<div class="relative h-64 w-full overflow-hidden rounded-[var(--radius-card)] bg-sunken">
		<Cropper
			image={src}
			bind:crop
			bind:zoom
			aspect={1}
			cropShape={shape === 'round' ? 'round' : 'rect'}
			minZoom={1}
			maxZoom={3}
			showGrid={shape !== 'round'}
			restrictPosition
			oncropcomplete={(event) => (area = event.pixels)}
		/>
	</div>

	<div class="flex items-center gap-3">
		<button
			type="button"
			aria-label="Zoom out"
			disabled={zoom <= 1}
			class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-full
				border border-line-strong text-ink-soft transition-colors duration-150
				focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus disabled:pointer-events-none
				disabled:opacity-40 control-hover:bg-hover control-hover:text-ink"
			onclick={() => (zoom = Math.max(1, zoom - 0.1))}
		>
			<Minus size={14} strokeWidth={2.2} />
		</button>

		<input
			type="range"
			min="1"
			max="3"
			step="0.01"
			bind:value={zoom}
			aria-label="Zoom"
			class="h-1 flex-1 cursor-pointer appearance-none rounded-full bg-line-strong accent-[var(--p-brand)]
				focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
		/>

		<button
			type="button"
			aria-label="Zoom in"
			disabled={zoom >= 3}
			class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-full
				border border-line-strong text-ink-soft transition-colors duration-150
				focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus disabled:pointer-events-none
				disabled:opacity-40 control-hover:bg-hover control-hover:text-ink"
			onclick={() => (zoom = Math.min(3, zoom + 0.1))}
		>
			<Plus size={14} strokeWidth={2.2} />
		</button>
	</div>

	<p class="text-center text-[0.75rem] leading-5 text-muted">
		Drag to move, scroll or pinch to zoom.
	</p>

	{#if failure}
		<p class="text-[0.8125rem] text-danger" role="alert">{failure}</p>
	{/if}
</div>
