<script lang="ts">
	/**
	 * The account menu.
	 *
	 * Holds the theme control, the account link, and sign-out: everything that is
	 * about the person rather than the product, in one place.
	 */
	import { LogOut, UserRound } from 'lucide-svelte';
	import ThemePicker from './ThemePicker.svelte';
	import UserAvatar from '#lib/components/ui/UserAvatar.svelte';
	import type { SessionView as Session } from '#lib/utils/permissions';

	let { session, avatar_url = null }: { session: Session; avatar_url?: string | null } = $props();

	let menuOpen = $state(false);
	let menuRoot: HTMLDivElement;

	function closeOnOutsideClick(event: MouseEvent): void {
		if (menuOpen && !event.composedPath().includes(menuRoot)) {
			menuOpen = false;
		}
	}
</script>

<svelte:document onclickcapture={closeOnOutsideClick} />

<div class="relative" bind:this={menuRoot}>
	<button
		type="button"
		class="group flex h-9 items-center gap-2 rounded-[var(--radius-control)] pr-2.5 pl-1
			whitespace-nowrap text-ink-soft transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-2
			focus-visible:outline-focus active:translate-y-px control-hover:bg-hover
			control-hover:text-ink"
		aria-expanded={menuOpen}
		aria-haspopup="menu"
		onclick={() => (menuOpen = !menuOpen)}
	>
		<UserAvatar user={session.user} src={avatar_url} size="sm" />
		<span class="hidden max-w-[10rem] truncate text-[0.8125rem] whitespace-nowrap sm:inline">
			{session.user.name}
		</span>
	</button>

	{#if menuOpen}
		<div
			class="absolute right-0 z-20 mt-2 w-56 overflow-hidden rounded-[var(--radius-card)]
				border border-line bg-raised shadow-card"
			role="menu"
		>
			<div class="border-b border-line px-3.5 py-3">
				<p class="truncate text-[0.8125rem] font-medium text-ink">{session.user.name}</p>
				<p class="truncate text-[0.75rem] text-muted">{session.user.role_name}</p>
			</div>

			<ThemePicker />

			<a
				href="/profile"
				class="flex h-9 items-center gap-2 px-3.5 text-[0.8125rem] text-ink-soft
					transition-colors duration-150 control-hover:bg-hover control-hover:text-ink"
				role="menuitem"
				onclick={() => (menuOpen = false)}
			>
				<UserRound size={15} strokeWidth={1.9} />
				Account
			</a>

			<form method="POST" action="/sign-out" class="border-t border-line">
				<button
					type="submit"
					class="flex h-9 w-full items-center gap-2 px-3.5 text-left
						text-[0.8125rem] text-ink-soft transition-colors duration-150
						control-hover:bg-danger control-hover:text-raised"
					role="menuitem"
				>
					<LogOut size={15} strokeWidth={1.9} />
					Sign out
				</button>
			</form>
		</div>
	{/if}
</div>
