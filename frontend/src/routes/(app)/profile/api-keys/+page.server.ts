import { error, fail } from '@sveltejs/kit';
import { ApiClientError } from '#lib/server/domain/models/error/api';
import {
	api_error_message,
	form_bool,
	form_int,
	form_string,
	is_unauthorized,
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
	const { usecases } = require_session(locals);
	try {
		return {
			keys: await usecases.api.profile.api_key.list({
				limit: numberParam(url, 'limit') ?? 25,
				offset: numberParam(url, 'offset') ?? 0
			})
		};
	} catch (cause) {
		if (is_unauthorized(cause)) error(401, 'Your session is no longer valid.');
		error(502, 'Your API keys could not be loaded. Try again in a moment.');
	}
};

function message(cause: unknown): string {
	if (cause instanceof ApiClientError && cause.code === 'API_KEY_NAME_CONFLICT')
		return 'You already have an API key with that name.';
	return api_error_message(cause, {
		fallback: 'The request failed. Please try again.',
		conflict: 'You already have an API key with that name.',
		not_found: 'That API key no longer exists.',
		unreachable: 'The API could not be reached. Try again in a moment.'
	});
}

export const actions: Actions = {
	create: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		try {
			const issued = await usecases.api.profile.api_key.create({
				name: form_string(form, 'name'),
				description: form_string(form, 'description')
			});
			return { key: issued.key };
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
	},
	setActive: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const id = form_int(form, 'id');
		const is_active = form_bool(form, 'is_active');
		if (id === null || id <= 0) return fail(400, { error: 'That API key no longer exists.' });
		try {
			await usecases.api.profile.api_key.set_active(id, { is_active });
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
			await usecases.api.profile.api_key.delete(id);
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: 'API key deleted.' };
	}
};
