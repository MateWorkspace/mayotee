import { sequence } from '@sveltejs/kit/hooks';
import type { Handle, ServerInit } from '@sveltejs/kit/hooks';
import { startup } from '#lib/server/composition';
import { application, infrastructure } from '#lib/server/composition';
import { THEME_COOKIE, read_preference, resolve as resolve_theme } from '#lib/stores/theme.svelte';

export const init: ServerInit = async () => {
	await startup();
};

const session: Handle = async ({ event, resolve }) => {
	const store = infrastructure.session_store(event.cookies);
	const usecases = application.for_store(store);
	event.locals.usecases = usecases;
	event.locals.session = await usecases.session.read();
	return resolve(event);
};

const theme: Handle = async ({ event, resolve }) => {
	const preference = read_preference(event.cookies.get(THEME_COOKIE));
	const header = event.request.headers.get('sec-ch-prefers-color-scheme');
	const mode =
		preference === 'system' ? (header === 'dark' ? 'dark' : 'light') : resolve_theme(preference);

	return resolve(event, {
		transformPageChunk: ({ html }) =>
			html.replace('%mayotee.theme%', mode).replace('data-theme="light"', `data-theme="${mode}"`)
	});
};

export const handle = sequence(session, theme);
