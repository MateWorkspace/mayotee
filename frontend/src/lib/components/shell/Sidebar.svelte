<script lang="ts">
	/**
	 * Navigation, filtered by what the session may open.
	 *
	 * Hiding a link is presentation only. Mayotee authorizes every request, so a
	 * hidden route is not protected by being hidden — it would simply fail.
	 *
	 * Collapsed, the rail keeps the icons and drops the words; a tooltip carries the
	 * label so a destination is still identifiable.
	 */
	import { page } from '$app/state';
	import { LayoutDashboard, ShieldCheck, Users, Key, KeyRound, UserRound } from 'lucide-svelte';
	import { has_any_permission } from '#lib/utils/permissions';
	import type { SessionView as Session } from '#lib/utils/permissions';
	import Logo from '#lib/components/ui/Logo.svelte';
	import { NAV_GROUPS } from '#lib/utils/nav';

	let {
		session,
		collapsed,
		on_navigate
	}: { session: Session; collapsed: boolean; on_navigate: () => void } = $props();

	/**
	 * Icons belong to this component, not the nav module.
	 *
	 * `NAV_GROUPS` is shared with the page header, which must stay free of
	 * components; the sidebar is the only reader that draws one.
	 */
	const ICONS: Record<string, typeof LayoutDashboard> = {
		'/dashboard': LayoutDashboard,
		'/users': Users,
		'/roles': ShieldCheck,
		'/permissions': KeyRound,
		'/api-keys': Key,
		'/profile': UserRound
	};

	const fallbackIcon = LayoutDashboard;

	const visible = $derived(
		NAV_GROUPS.map((group) => ({
			...group,
			items: group.items.filter(
				(item) => item.permissions === undefined || has_any_permission(session, item.permissions)
			)
		})).filter((group) => group.items.length > 0)
	);

	const pathname = $derived(page.url.pathname);
</script>

<div class="flex h-full flex-col">
	<div class="flex h-16 shrink-0 items-center gap-2.5 {collapsed ? 'justify-center' : 'px-5'}">
		<Logo height={collapsed ? 24 : 32} />
		{#if !collapsed}
			<span class="text-sm font-semibold tracking-tight whitespace-nowrap text-ink">Mayotee</span>
		{/if}
	</div>

	<nav class="flex-1 overflow-x-hidden overflow-y-auto py-2">
		{#each visible as group (group.label)}
			<div class="mb-5">
				{#if collapsed}
					<div class="mx-3 mb-2 border-t border-line first:hidden"></div>
				{:else}
					<p class="mb-2 px-5 text-[0.75rem] font-medium text-muted">{group.label}</p>
				{/if}

				<ul class="flex flex-col gap-0.5 px-3">
					{#each group.items as item (item.href)}
						{@const active = pathname === item.href || pathname.startsWith(`${item.href}/`)}
						{@const Icon = ICONS[item.href] ?? fallbackIcon}
						{@const target = item.href}
						<li>
							<a
								href={target}
								onclick={on_navigate}
								aria-current={active ? 'page' : undefined}
								title={collapsed ? item.label : undefined}
								class="group flex h-9 items-center gap-2.5 rounded-[var(--radius-control)]
									text-[0.8125rem] transition-colors duration-150
									{collapsed ? 'justify-center px-0' : 'px-2.5'}
									{active
									? 'bg-accent-soft font-medium text-ink control-hover:bg-brand control-hover:text-on-brand'
									: 'text-ink-soft control-hover:bg-hover control-hover:text-ink'}"
							>
								<Icon
									size={collapsed ? 18 : 16}
									strokeWidth={1.9}
									class="shrink-0 transition-colors duration-150 {active
										? 'text-brand group-control-hover:text-on-brand'
										: 'text-muted group-control-hover:text-ink'}"
								/>
								{#if !collapsed}
									<span class="whitespace-nowrap">{item.label}</span>
								{/if}
							</a>
						</li>
					{/each}
				</ul>
			</div>
		{/each}
	</nav>
</div>
