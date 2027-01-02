<script lang="ts">
	import AppShell from '#lib/components/shell/AppShell.svelte';
	import ToastViewport from '#lib/components/toast/ToastViewport.svelte';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();
</script>

<AppShell session={data.session} avatar_url={data.avatar_url} collapsed={data.collapsed}>
	{@render children()}
</AppShell>

<ToastViewport />
