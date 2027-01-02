import { redirect } from '@sveltejs/kit';
import { read_collapsed, SIDEBAR_COOKIE } from '#lib/stores/sidebar.svelte';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, url, cookies }) => {
	if (locals.session.kind !== 'authenticated') {
		const target = url.pathname + url.search;
		redirect(303, `/sign-in?from=${encodeURIComponent(target)}`);
	}

	const avatar_url = await locals.usecases.api.profile.account
		.get()
		.then((account) => account.avatar_url)
		.catch(() => null);

	return {
		session: locals.session.session,
		avatar_url,
		collapsed: read_collapsed(cookies.get(SIDEBAR_COOKIE))
	};
};
