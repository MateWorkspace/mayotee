<script lang="ts">
	import { page } from '$app/state';
	import PageHeader from '#lib/components/ui/PageHeader.svelte';
	import { breadcrumb_for } from '#lib/utils/nav';

	const trail = $derived(breadcrumb_for(page.url.pathname, 'Dashboard'));
</script>

<svelte:head><title>Dashboard · Mayotee</title></svelte:head>

<PageHeader
	breadcrumbs={trail}
	title="Dashboard"
	description="Select a section from the sidebar."
/>
