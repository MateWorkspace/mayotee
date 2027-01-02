<script lang="ts">
	/**
	 * A veil over a region that is re-reading its data.
	 *
	 * Distinct from the first-load skeleton: the skeleton replaces rows that do not
	 * exist yet, while this covers rows that do, because they are about to be
	 * replaced. Keeping the old rows visible under a translucent wash is what stops
	 * the table collapsing and re-expanding on every keystroke pause.
	 *
	 * A refresh against a local API finishes in about 28ms. Shown for exactly its
	 * duration, the veil was a single frame: invisible, which reads as nothing
	 * having happened. It is therefore held for a short minimum, long enough to
	 * register and short enough not to feel like a delay. A genuinely slow request
	 * stays as long as it takes; the minimum only ever extends the brief ones, and
	 * an extension is a hold rather than a re-animation, so the veil does not
	 * flicker back in at the end.
	 */
	import { LoaderCircle } from 'lucide-svelte';

	/** How long a brief refresh stays visible. */
	const MIN_VISIBLE_MS = 400;
	/** Must match the overlay's opacity transition. */
	const FADE_MS = 140;

	let { active, label = 'Updating' }: { active: boolean; label?: string } = $props();

	/** Kept mounted while either appearing or fading away. */
	let mounted = $state(false);
	/** Drives the fade; false only after the hold is over. */
	let opaque = $state(false);
	let shownAt = 0;
	let timer: ReturnType<typeof setTimeout> | null = null;
	let clearTimer: ReturnType<typeof setTimeout> | null = null;

	$effect(() => {
		if (clearTimer !== null) {
			clearTimeout(clearTimer);
			clearTimer = null;
		}

		if (active) {
			if (timer !== null) {
				clearTimeout(timer);
				timer = null;
			}
			if (!mounted) {
				mounted = true;
				shownAt = performance.now();
			}
			// Start opaque on the next frame so the fade-in actually runs.
			requestAnimationFrame(() => (opaque = true));
			return;
		}

		if (!mounted) {
			return;
		}

		// Released: hold what is left of the minimum, then fade out and unmount.
		const remaining = MIN_VISIBLE_MS - (performance.now() - shownAt);
		if (remaining > 0) {
			timer = setTimeout(() => {
				timer = null;
				opaque = false;
			}, remaining);
		} else {
			opaque = false;
		}

		clearTimer = setTimeout(
			() => {
				clearTimer = null;
				if (!active) {
					mounted = false;
				}
			},
			Math.max(remaining, 0) + FADE_MS
		);
	});

	// A pending release must not fire into a component that is gone.
	$effect(() => () => {
		for (const handle of [timer, clearTimer]) {
			if (handle !== null) {
				clearTimeout(handle);
			}
		}
	});
</script>

{#if mounted}
	<div
		class="overlay absolute inset-0 z-10 flex items-center justify-center {opaque ? 'on' : ''}"
		role="status"
		aria-busy="true"
		aria-live="polite"
	>
		<!--
			A raised chip rather than a bare spinner: the wash softens the rows to the
			point that a thin ring in body colour disappears into them. Carrying the
			word as well means the state is readable at a glance, not inferred from a
			small rotating glyph.
		-->
		<span
			class="inline-flex h-8 items-center gap-2 rounded-full border border-line bg-raised
				px-3 text-[0.8125rem] text-ink-soft shadow-card"
		>
			<span class="spin">
				<LoaderCircle size={14} strokeWidth={2.2} aria-hidden="true" />
			</span>
			{label}
		</span>
	</div>
{/if}

<style>
	.overlay {
		/*
		 * Tinted with the page surface rather than a scrim: the rows stay legible
		 * underneath, so the person keeps their place while the refresh lands.
		 */
		background: color-mix(in oklab, var(--p-surface) 62%, transparent);
		backdrop-filter: blur(1.5px);
		opacity: 0;
		transition: opacity 140ms ease-out;
	}

	/* A class rather than an animation, so the hold can end mid-fade cleanly. */
	.overlay.on {
		opacity: 1;
	}

	.spin {
		display: inline-flex;
		animation: spin 800ms linear infinite;
	}

	@keyframes spin {
		to {
			transform: rotate(1turn);
		}
	}

	/*
	 * The global reduced-motion rule collapses durations to near zero, which would
	 * leave a spinner snapping rather than still. A refresh under that preference
	 * says its piece through the label alone.
	 */
	@media (prefers-reduced-motion: reduce) {
		.spin {
			animation: none;
		}

		.overlay {
			backdrop-filter: none;
		}
	}
</style>
