import { error } from '@sveltejs/kit';
import { is_unauthorized, require_permission, require_session } from '#lib/server/presentation';
import type { PageServerLoad } from './$types';

function numberParam(url: URL, name: string): number | undefined {
	const value = url.searchParams.get(name);
	if (value === null || value === '') return undefined;
	const parsed = Number(value);
	return Number.isInteger(parsed) && parsed >= 0 ? parsed : undefined;
}

export const load: PageServerLoad = async ({ locals, url }) => {
	const { session, usecases } = require_session(locals);
	require_permission(session, 'permission:list', 'Your role may not list permissions.');
	try {
		const permissions = await usecases.api.admin.permission.list({
			name_contains: url.searchParams.get('name_contains')?.trim() || undefined,
			limit: numberParam(url, 'limit') ?? 25,
			offset: numberParam(url, 'offset') ?? 0
		});
		return { permissions };
	} catch (cause) {
		if (is_unauthorized(cause)) error(401, 'Your session is no longer valid.');
		error(502, 'The API could not be reached. Try again in a moment.');
	}
};
