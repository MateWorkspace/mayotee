<script lang="ts">
	/**
	 * Colour mode, as a menu row.
	 *
	 * Shaped like the Account and Sign out rows so the menu reads as one list.
	 * Clicking cycles system → light → dark. The row names the current preference in
	 * parentheses, set back so the word "Theme" stays the label and the value does
	 * not compete with it, and repeats it as the trailing icon.
	 */
	import { Brush, Monitor, Moon, Sun } from 'lucide-svelte';
	import { current_theme, set_theme, THEMES, type Theme } from '#lib/stores/theme.svelte';

	const ICONS = { system: Monitor, light: Sun, dark: Moon } as const;
	const LABELS: Record<Theme, string> = {
		system: 'System',
		light: 'Light',
		dark: 'Dark'
	};

	const active = $derived(current_theme());
	const CurrentIcon = $derived(ICONS[active]);

	function cycle(): void {
		const index = THEMES.indexOf(active);
		set_theme(THEMES[(index + 1) % THEMES.length] ?? 'system');
	}
</script>

<button
	type="button"
	class="flex h-9 w-full items-center gap-2 px-3.5 text-[0.8125rem] text-ink-soft
		transition-colors duration-150 focus-visible:outline-2 focus-visible:-outline-offset-2
		focus-visible:outline-offset-2 focus-visible:outline-focus control-hover:bg-hover
		control-hover:text-ink"
	role="menuitem"
	aria-label="Theme: {LABELS[active]}. Change theme"
	title="Theme: {LABELS[active]}"
	onclick={cycle}
>
	<Brush size={15} strokeWidth={1.9} />
	<span class="flex flex-1 items-baseline gap-1 text-left">
		Theme
		<span class="theme-value">({LABELS[active]})</span>
	</span>

	<CurrentIcon size={15} strokeWidth={1.9} aria-hidden="true" class="text-muted" />
</button>

<style>
	/*
	 * The value is a footnote to the label, not a second label: softened to the
	 * muted tone at partial opacity so it reads at a glance without pulling the eye
	 * the way the row's own name does.
	 */
	.theme-value {
		color: color-mix(in oklab, var(--p-muted) 70%, transparent);
	}
</style>
