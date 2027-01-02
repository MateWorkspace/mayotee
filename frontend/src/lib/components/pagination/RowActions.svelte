<script lang="ts">
	/**
	 * Icon-only row actions.
	 *
	 * Each button carries an `aria-label` and a `title`, because the icon alone is
	 * not a name: a screen reader and a hovering mouse both need the word.
	 */
	import type { Action } from './types';

	let { actions }: { actions: readonly Action[] } = $props();
</script>

<div class="inline-flex items-center gap-0.5">
	{#each actions as action (action.label)}
		{@const Icon = action.icon}
		<button
			type="button"
			aria-label={action.label}
			title={action.label}
			class="inline-flex h-8 w-8 items-center justify-center rounded-[var(--radius-control)]
				transition-colors duration-150 focus-visible:outline-2
				focus-visible:outline-offset-2 focus-visible:outline-focus active:translate-y-px
				{action.tone === 'danger'
				? 'text-muted control-hover:bg-danger control-hover:text-raised'
				: 'text-muted control-hover:bg-brand control-hover:text-on-brand'}"
			onclick={action.on_click}
		>
			<Icon size={16} strokeWidth={1.9} />
		</button>
	{/each}
</div>
