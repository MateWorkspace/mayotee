import { error, fail } from '@sveltejs/kit';
import {
	api_error_message,
	form_checked,
	form_int,
	form_string,
	is_unauthorized,
	require_permission,
	require_session
} from '#lib/server/presentation';
import type { Actions, PageServerLoad } from './$types';

const PAGE_SIZE = 10;

function numberParam(url: URL, name: string): number | undefined {
	const value = url.searchParams.get(name);
	if (value === null || value === '') return undefined;
	const parsed = Number(value);
	return Number.isInteger(parsed) && parsed >= 0 ? parsed : undefined;
}

export const load: PageServerLoad = async ({ locals, url }) => {
	const { session, usecases } = require_session(locals);
	require_permission(session, 'role:list');
	const selected = numberParam(url, 'selected');
	try {
		const roles = await usecases.api.admin.role.list({
			name_contains: url.searchParams.get('name_contains')?.trim() || undefined,
			limit: PAGE_SIZE,
			offset: numberParam(url, 'offset') ?? 0
		});
		const catalog = await usecases.api.admin.permission.list_grouped().catch(() => null);
		const grants =
			selected !== undefined
				? await usecases.api.admin.role_permission.get(selected).catch(() => null)
				: null;
		return {
			roles,
			catalog,
			grants: grants?.data ?? null,
			selected: selected ?? null,
			pageSize: PAGE_SIZE
		};
	} catch (cause) {
		if (is_unauthorized(cause)) error(401, 'Your session is no longer valid.');
		error(502, 'The API could not be reached. Try again in a moment.');
	}
};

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
		const slug = form_string(form, 'slug');
		const name = form_string(form, 'name');
		if (slug === '' || name === '') return fail(400, { error: 'Slug and name are required.' });
		try {
			await usecases.api.admin.role.create({
				slug,
				name,
				description: form_string(form, 'description'),
				is_default: false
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
		if (id === null || id <= 0) return fail(400, { error: 'That role no longer exists.' });
		const name = form_string(form, 'name');
		const description = form_string(form, 'description');
		try {
			await usecases.api.admin.role.update(id, {
				name: name === '' ? undefined : name,
				description: description === '' ? undefined : description
			});
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: 'Role updated.' };
	},
	delete: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const id = form_int(await request.formData(), 'id');
		if (id === null || id <= 0) return fail(400, { error: 'That role no longer exists.' });
		try {
			await usecases.api.admin.role.delete(id);
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: 'Role deleted.' };
	},
	grant: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const role_id = form_int(form, 'role_id');
		const permission_id = form_int(form, 'permission_id');
		const grant = form_checked(form, 'grant');
		if (role_id === null || permission_id === null)
			return fail(400, { error: 'That permission or role no longer exists.' });
		try {
			if (grant) await usecases.api.admin.role_permission.grant(role_id, { permission_id });
			else await usecases.api.admin.role_permission.revoke(role_id, permission_id);
		} catch (cause) {
			return fail(400, { error: message(cause) });
		}
		return { message: grant ? 'Permission enabled.' : 'Permission disabled.' };
	}
};
