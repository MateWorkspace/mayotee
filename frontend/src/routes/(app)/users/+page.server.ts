import { error, fail } from '@sveltejs/kit';
import {
	api_error_message,
	form_bool,
	form_int,
	form_string,
	is_unauthorized,
	require_permission,
	require_session
} from '#lib/server/presentation';
import type { Actions, PageServerLoad } from './$types';

const PAGE_SIZE = 10;

export const load: PageServerLoad = async ({ locals, url }) => {
	const { session, usecases } = require_session(locals);
	require_permission(session, 'user:list');
	try {
		const [users, roles] = await Promise.all([
			usecases.api.admin.user.list({
				role_id: numberParam(url, 'role_id'),
				is_active: boolParam(url, 'is_active'),
				search: url.searchParams.get('search')?.trim() || undefined,
				limit: numberParam(url, 'limit') ?? PAGE_SIZE,
				offset: numberParam(url, 'offset') ?? 0
			}),
			usecases.api.admin.role.list({ limit: 100 }).catch(() => null)
		]);
		return { users, roles: roles?.data ?? [] };
	} catch (cause) {
		if (is_unauthorized(cause)) error(401, 'Your session is no longer valid.');
		if (
			cause instanceof Error &&
			'status' in cause &&
			(cause as { status?: number }).status === 403
		)
			error(403, 'Your role may not view this page.');
		error(502, 'The API could not be reached. Try again in a moment.');
	}
};

function numberParam(url: URL, name: string): number | undefined {
	const value = url.searchParams.get(name);
	if (value === null || value === '') return undefined;
	const parsed = Number(value);
	return Number.isInteger(parsed) && parsed >= 0 ? parsed : undefined;
}
function boolParam(url: URL, name: string): boolean | undefined {
	const value = url.searchParams.get(name);
	return value === 'true' ? true : value === 'false' ? false : undefined;
}

function message(cause: unknown): string {
	return api_error_message(cause, {
		fallback: 'The request failed. Please try again.',
		forbidden: 'Your role does not permit this action.',
		conflict: 'That change conflicts with existing data.',
		invalid: (value) => value || 'The API rejected the values. Check the fields and try again.',
		unreachable: 'The API could not be reached. Try again in a moment.'
	});
}

export const actions: Actions = {
	create: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const role_id = form_int(form, 'role_id');
		const name = form_string(form, 'name');
		const username = form_string(form, 'username');
		const password = form_string(form, 'password');
		if (role_id === null || role_id <= 0) return fail(400, { error: 'Choose a role.' });
		if (name === '' || username === '' || password === '')
			return fail(400, { error: 'Name, username, and password are required.' });
		try {
			await usecases.api.admin.user.create({
				role_id,
				name,
				username,
				password,
				bio: form_string(form, 'bio'),
				is_active: form_bool(form, 'is_active')
			});
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: `Created ${name}.` };
	},
	update: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const id = form_int(form, 'id');
		if (id === null || id <= 0) return fail(400, { error: 'That user no longer exists.' });
		const name = form_string(form, 'name');
		const bio = form_string(form, 'bio');
		const role_id = form_int(form, 'role_id');
		try {
			await usecases.api.admin.user.update(id, {
				name: name === '' ? undefined : name,
				bio: bio === '' ? undefined : bio,
				role_id: role_id !== null && role_id > 0 ? role_id : undefined,
				is_active: form_bool(form, 'is_active')
			});
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: 'User updated.' };
	},
	resetPassword: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const id = form_int(form, 'id');
		const new_password = form_string(form, 'new_password');
		const confirmation = form_string(form, 'confirmation');
		if (id === null || id <= 0) return fail(400, { error: 'That user no longer exists.' });
		if (new_password === '') return fail(400, { error: 'Enter the new password.' });
		if (new_password !== confirmation)
			return fail(400, { error: 'The new passwords do not match.' });
		try {
			await usecases.api.admin.user.reset_password(id, { new_password });
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: 'Password changed.' };
	},
	delete: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const id = form_int(await request.formData(), 'id');
		if (id === null || id <= 0) return fail(400, { error: 'That user no longer exists.' });
		try {
			await usecases.api.admin.user.delete(id);
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: 'User deleted.' };
	}
};
