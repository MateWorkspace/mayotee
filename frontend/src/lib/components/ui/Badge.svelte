<script lang="ts">
	/** A status chip. The tone carries meaning; the text carries it too. */
	import type { Snippet } from 'svelte';

	type Tone = 'neutral' | 'success' | 'danger' | 'warn' | 'accent';

	let { tone = 'neutral', children }: { tone?: Tone; children: Snippet } = $props();

	const TONES: Record<Tone, string> = {
		neutral: 'bg-sunken text-ink-soft border-line',
		success: 'bg-success-soft text-success border-success/30',
		danger: 'bg-danger-soft text-danger border-danger/30',
		warn: 'bg-warn-soft text-warn border-warn/30',
		accent: 'bg-accent-soft text-ink border-accent/40'
	};
</script>

<span
	class="inline-flex h-6 items-center rounded-full border px-2.5 text-[0.75rem] font-medium {TONES[
		tone
	]}"
>
	{@render children()}
</span>
