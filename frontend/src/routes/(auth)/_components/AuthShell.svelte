<script lang="ts">
	import type { Snippet } from 'svelte';
	import CenteredPage from '#lib/components/shell/CenteredPage.svelte';
	import Logo from '#lib/components/ui/Logo.svelte';

	let {
		title,
		subtitle,
		children,
		footer
	}: {
		title: string;
		subtitle: string;
		children: Snippet;
		footer?: Snippet;
	} = $props();
</script>

<CenteredPage class="px-4 py-12">
	<div class="w-full max-w-[24rem]">
		<div class="mb-8 flex flex-col items-center gap-3 text-center">
			<Logo height={56} />
			<div>
				<h1 class="text-[1.25rem] font-semibold tracking-tight text-ink">{title}</h1>
				<p class="mt-1 text-[0.8125rem] text-muted">{subtitle}</p>
			</div>
		</div>

		<div class="rounded-[var(--radius-card)] border border-line bg-raised p-6 shadow-card">
			{@render children()}
		</div>

		{#if footer}
			<div class="mt-5 text-center text-[0.8125rem]">
				{@render footer()}
			</div>
		{/if}
	</div>
</CenteredPage>
