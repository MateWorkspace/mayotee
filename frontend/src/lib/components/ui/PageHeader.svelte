<script lang="ts">
	/**
	 * Page title, one line of orientation, and the page's primary action.
	 *
	 * A trail above the title says where the page sits. It is derived from the same
	 * nav list the sidebar renders, so a section cannot be called one thing in the
	 * chrome and another in the header.
	 */
	import type { Snippet } from 'svelte';
	import { ChevronRight } from 'lucide-svelte';

	let {
		title,
		description,
		breadcrumbs = [],
		actions
	}: {
		title: string;
		description?: string;
		/**
		 * Ancestors, outermost first. The page itself is `title` and is not repeated.
		 *
		 * Labels only: a trail here describes where a page sits in the shell, and
		 * every ancestor is either a section (not a destination) or the page's own
		 * list, which the reader is already on or one click from the sidebar.
		 */
		breadcrumbs?: readonly { label: string }[];
		actions?: Snippet;
	} = $props();
</script>

<header class="mb-6 flex flex-wrap items-start justify-between gap-4">
	<div class="min-w-0">
		{#if breadcrumbs.length > 0}
			<!--
				Plain text for the section and the page, a link only when a crumb names a
				destination. The last crumb is never a link: it is where the reader is.
			-->
			<nav aria-label="Breadcrumb" class="mb-1.5">
				<ol class="flex flex-wrap items-center gap-1 text-[0.75rem]">
					{#each breadcrumbs as crumb, index (crumb.label)}
						<li class="flex items-center gap-1">
							{#if index > 0}
								<ChevronRight size={12} strokeWidth={2} aria-hidden="true" class="text-muted" />
							{/if}
							<span class="text-muted">{crumb.label}</span>
						</li>
					{/each}
				</ol>
			</nav>
		{/if}

		<h1 class="text-[1.375rem] font-semibold tracking-tight text-ink">{title}</h1>
		{#if description}
			<p class="mt-1 text-[0.8125rem] text-muted">{description}</p>
		{/if}
	</div>

	{#if actions}
		<div class="flex shrink-0 items-center gap-2">{@render actions()}</div>
	{/if}
</header>
