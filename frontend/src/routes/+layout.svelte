<script lang="ts">
	import './layout.css';
	import { onMount } from 'svelte';
	import favicon from '#lib/assets/favicon.svg';
	import { init_theme, watch_system } from '#lib/stores/theme.svelte';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();

	onMount(() => {
		init_theme(data.theme);
		return watch_system(() => undefined);
	});
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<meta name="description" content="Mayotee account and access management dashboard." />
	<title>Mayotee</title>
</svelte:head>

{@render children()}
