/**
 * Colour mode.
 *
 * Three preferences, not two: `system` follows the operating system and is the
 * default, so a visitor who never chose gets what their machine expects. The
 * *resolved* mode (what `data-theme` actually says) is always `light` or `dark`.
 *
 * The server renders the resolved mode from a cookie so the first paint is already
 * correct; this store keeps the browser and the cookie in step afterwards.
 */
export type Theme = 'system' | 'light' | 'dark';
export type Resolved = 'light' | 'dark';

export const THEMES: readonly Theme[] = ['system', 'light', 'dark'];

const COOKIE = 'mayotee_theme';
const DARK_QUERY = '(prefers-color-scheme: dark)';

function prefersDark(): boolean {
	if (typeof window === 'undefined') {
		return false;
	}
	return window.matchMedia(DARK_QUERY).matches;
}

/** What a preference resolves to right now. */
export function resolve(theme: Theme): Resolved {
	if (theme === 'system') {
		return prefersDark() ? 'dark' : 'light';
	}
	return theme;
}

/** Read the preference from the cookie; `system` when it is absent or invalid. */
export function read_preference(cookie: string | undefined): Theme {
	return cookie === 'light' || cookie === 'dark' ? cookie : 'system';
}

let preference = $state<Theme>('system');

/**
 * Apply the stored preference.
 *
 * Called once from the root layout's `onMount`, so it never runs during SSR where
 * `document` does not exist.
 */
export function init_theme(initial: Theme): void {
	preference = initial;
	document.documentElement.dataset.theme = resolve(initial);
}

export function current_theme(): Theme {
	return preference;
}

export function set_theme(next: Theme): void {
	preference = next;

	if (typeof document !== 'undefined') {
		document.documentElement.dataset.theme = resolve(next);
		// A year is long enough to be remembered and short enough to be reviewed.
		document.cookie = `${COOKIE}=${next}; path=/; max-age=31536000; samesite=lax`;
	}
}

/**
 * Follow the operating system while the preference is `system`.
 *
 * Without this, a visitor whose OS flips to dark at sunset keeps the light page
 * until they reload.
 */
export function watch_system(resolveNow: () => void): () => void {
	if (typeof window === 'undefined') {
		return () => undefined;
	}

	const query = window.matchMedia(DARK_QUERY);
	const onChange = (): void => {
		if (preference === 'system') {
			document.documentElement.dataset.theme = resolve(preference);
			resolveNow();
		}
	};

	query.addEventListener('change', onChange);
	return () => query.removeEventListener('change', onChange);
}

/** The cookie name, for the server-rendered layout. */
export const THEME_COOKIE = COOKIE;
