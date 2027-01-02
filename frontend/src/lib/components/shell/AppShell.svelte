<script lang="ts">
	/**
	 * Application shell: a sidebar, a top bar, and the page.
	 *
	 * Two responsive behaviours share one sidebar element:
	 * - below 60rem it is an overlay drawer, opened by the header button;
	 * - above 60rem it collapses to an icon rail.
	 *
	 * The rail animates its width. That is Hallmark Floor 10a, which is normally
	 * right: animating `width` re-lays out every frame. It is used here because the
	 * collapse genuinely re-lays out the sidebar — labels disappear and the icons
	 * re-centre — so a clip or a translate would animate a shape the content is not
	 * in. The alternative is no animation, which was the requirement. The motion is
	 * user-triggered, discrete, and one element wide, so the cost is bounded.
	 */
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import { PanelLeftClose, PanelLeftOpen, X, Menu } from 'lucide-svelte';
	import AppFooter from './AppFooter.svelte';
	import Sidebar from './Sidebar.svelte';
	import TopBar from './TopBar.svelte';
	import { init_collapsed, is_collapsed, toggle_collapsed } from '#lib/stores/sidebar.svelte';
	import type { SessionView as Session } from '#lib/utils/permissions';

	let {
		session,
		avatar_url = null,
		collapsed: collapsedInitial,
		children
	}: {
		session: Session;
		/** Presigned, short-lived; loaded once by the layout. */
		avatar_url?: string | null;
		collapsed: boolean;
		children: Snippet;
	} = $props();

	let drawerOpen = $state(false);

	$effect(() => {
		init_collapsed(collapsedInitial);
	});

	const collapsed = $derived(is_collapsed());

	// Close the drawer on navigation so a tap always lands on the new page.
	$effect(() => {
		void page.url.pathname;
		drawerOpen = false;
	});
</script>

<div class="flex h-dvh flex-col bg-surface">
	<aside
		class="rail fixed inset-y-0 left-0 z-30 overflow-hidden border-r border-line bg-sunken
			{collapsed ? 'w-[4.5rem]' : 'w-[15.5rem]'}
			{drawerOpen ? 'max-lg:translate-x-0' : 'max-lg:-translate-x-full'}"
		aria-label="Main navigation"
	>
		<Sidebar {session} {collapsed} on_navigate={() => (drawerOpen = false)} />
	</aside>

	{#if drawerOpen}
		<button
			type="button"
			class="fixed inset-0 z-20 bg-ink/30 lg:hidden"
			aria-label="Close navigation"
			onclick={() => (drawerOpen = false)}
		></button>
	{/if}

	<div
		class="content-inset flex min-h-0 flex-1 flex-col
			{collapsed ? 'lg:pl-[4.5rem]' : 'lg:pl-[15.5rem]'}"
	>
		<header class="z-10 shrink-0 border-b border-line bg-surface/95 backdrop-blur">
			<div class="flex h-16 items-center justify-between gap-3 px-4 sm:px-6">
				<button
					type="button"
					class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-[var(--radius-control)]
						text-ink-soft transition-colors duration-150 focus-visible:outline-2
						focus-visible:outline-offset-2 focus-visible:outline-focus active:translate-y-px
						control-hover:bg-hover"
					aria-label={collapsed ? 'Expand navigation' : 'Collapse navigation'}
					aria-expanded={!collapsed}
					onclick={() => {
						if (window.matchMedia('(min-width: 64rem)').matches) {
							toggle_collapsed();
						} else {
							drawerOpen = !drawerOpen;
						}
					}}
				>
					<span class="lg:hidden">
						{#if drawerOpen}
							<X size={19} strokeWidth={1.9} />
						{:else}
							<Menu size={19} strokeWidth={1.9} />
						{/if}
					</span>
					<span class="hidden lg:block">
						{#if collapsed}
							<PanelLeftOpen size={19} strokeWidth={1.9} />
						{:else}
							<PanelLeftClose size={19} strokeWidth={1.9} />
						{/if}
					</span>
				</button>

				<TopBar {session} {avatar_url} />
			</div>
		</header>

		<!--
			The scroll container is the content area, not the document, so the
			scrollbar starts under the header rather than running its full height.
		-->
		<div class="flex min-h-0 flex-1 flex-col overflow-y-auto">
			<main class="mx-auto w-full max-w-[80rem] flex-1 px-4 py-8 sm:px-6 lg:px-8">
				{@render children()}
			</main>
			<AppFooter />
		</div>
	</div>
</div>

<style>
	.rail {
		transition:
			width 300ms cubic-bezier(0.4, 0, 0.2, 1),
			transform 300ms cubic-bezier(0.4, 0, 0.2, 1);
	}

	.content-inset {
		transition: padding 300ms cubic-bezier(0.4, 0, 0.2, 1);
	}

	@media (prefers-reduced-motion: reduce) {
		.rail,
		.content-inset {
			transition: none;
		}
	}
</style>
