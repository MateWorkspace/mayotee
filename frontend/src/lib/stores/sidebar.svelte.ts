/**
 * Whether the sidebar is collapsed on wide screens.
 *
 * Persisted in a cookie so the server renders the correct width on the first
 * paint — a layout that reflows after hydration is the one thing worse than a
 * wide sidebar. Below 60rem the sidebar is a drawer instead, and this preference
 * does not apply.
 */
const COOKIE = 'mayotee_sidebar';

export function read_collapsed(cookie: string | undefined): boolean {
	return cookie === 'collapsed';
}

let collapsed = $state(false);

export function init_collapsed(initial: boolean): void {
	collapsed = initial;
}

export function is_collapsed(): boolean {
	return collapsed;
}

export function set_collapsed(next: boolean): void {
	collapsed = next;
	if (typeof document !== 'undefined') {
		document.cookie = `${COOKIE}=${next ? 'collapsed' : 'expanded'}; path=/; max-age=31536000; samesite=lax`;
	}
}

export function toggle_collapsed(): void {
	set_collapsed(!collapsed);
}

export const SIDEBAR_COOKIE = COOKIE;
