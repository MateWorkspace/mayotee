<script lang="ts">
	import type { Snippet } from 'svelte';
	import AppFooter from './AppFooter.svelte';

	let { children, class: spacing = '' }: { children: Snippet; class?: string } = $props();
</script>

<div class="flex min-h-dvh flex-col bg-surface">
	<main class={['grid flex-1 place-items-center', spacing]}>
		{@render children()}
	</main>
	<AppFooter />
</div>
