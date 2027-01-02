import type { LayoutServerLoad } from './$types';
import { THEME_COOKIE, read_preference, resolve } from '#lib/stores/theme.svelte';

export const load: LayoutServerLoad = ({ cookies, request }) => {
	const theme = read_preference(cookies.get(THEME_COOKIE));
	const header = request.headers.get('sec-ch-prefers-color-scheme');
	const mode = theme === 'system' ? (header === 'dark' ? 'dark' : 'light') : resolve(theme);
	return { theme, mode };
};
