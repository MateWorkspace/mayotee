import { error, fail } from '@sveltejs/kit';
import {
	api_error_message,
	form_bool,
	form_int,
	is_unauthorized,
	require_permission,
	require_session
} from '#lib/server/presentation';
import type { Actions, PageServerLoad } from './$types';

function numberParam(url: URL, name: string): number | undefined {
	const value = url.searchParams.get(name);
	if (value === null || value === '') return undefined;
	const parsed = Number(value);
	return Number.isInteger(parsed) && parsed >= 0 ? parsed : undefined;
}

export const load: PageServerLoad = async ({ locals, url }) => {
	const { session, usecases } = require_session(locals);
	require_permission(session, 'apikey:list', 'Your role may not view API keys.');
	try {
		const keys = await usecases.api.admin.api_key.list({
			name_contains: url.searchParams.get('name_contains')?.trim() || undefined,
			limit: numberParam(url, 'limit') ?? 25,
			offset: numberParam(url, 'offset') ?? 0
		});
		return { keys };
	} catch (cause) {
		if (is_unauthorized(cause)) error(401, 'Your session is no longer valid.');
		error(502, 'The API could not be reached. Try again in a moment.');
	}
};

function message(cause: unknown): string {
	return api_error_message(cause, {
		fallback: 'The request failed. Please try again.',
		forbidden: 'Your role does not permit this action.',
		not_found: 'That API key no longer exists.',
		conflict: 'That change conflicts with the current API key.',
		unreachable: 'The API could not be reached. Try again in a moment.'
	});
}

export const actions: Actions = {
	setActive: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const id = form_int(form, 'id');
		const is_active = form_bool(form, 'is_active');
		if (id === null || id <= 0) return fail(400, { error: 'That API key no longer exists.' });
		try {
			await usecases.api.admin.api_key.set_active(id, { is_active });
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: is_active ? 'API key activated.' : 'API key deactivated.' };
	},
	delete: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const id = form_int(await request.formData(), 'id');
		if (id === null || id <= 0) return fail(400, { error: 'That API key no longer exists.' });
		try {
			await usecases.api.admin.api_key.delete(id);
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: 'API key deleted.' };
	}
};
