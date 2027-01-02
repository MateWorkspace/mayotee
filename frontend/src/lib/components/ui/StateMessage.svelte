<script lang="ts">
	/**
	 * The three states a data region can be in besides full.
	 *
	 * A table that only draws its full state has drawn a quarter of the screen,
	 * so empty and error are components rather than an afterthought.
	 */
	import type { Snippet } from 'svelte';
	import { Inbox, TriangleAlert } from 'lucide-svelte';

	let {
		title,
		description,
		tone = 'empty',
		action
	}: {
		title: string;
		description: string;
		tone?: 'empty' | 'error';
		action?: Snippet;
	} = $props();
</script>

<div class="flex flex-col items-center justify-center gap-3 px-6 py-14 text-center">
	<div
		class="flex h-11 w-11 items-center justify-center rounded-full {tone === 'error'
			? 'bg-danger-soft text-danger'
			: 'bg-tint text-accent'}"
	>
		{#if tone === 'error'}
			<TriangleAlert size={20} strokeWidth={1.75} />
		{:else}
			<Inbox size={20} strokeWidth={1.75} />
		{/if}
	</div>

	<p class="text-sm font-medium text-ink">{title}</p>
	<p class="max-w-sm text-[0.8125rem] text-muted">{description}</p>

	{#if action}
		<div class="mt-1">{@render action()}</div>
	{/if}
</div>
