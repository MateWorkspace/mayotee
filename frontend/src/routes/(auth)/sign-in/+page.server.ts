import { fail, redirect } from '@sveltejs/kit';
import { api_error_message } from '#lib/server/presentation';
import { form_string } from '#lib/server/presentation';
import { is_unauthorized } from '#lib/server/presentation';
import type { Actions, PageServerLoad } from './$types';

function safe_from(value: FormDataEntryValue | null): string | null {
	if (typeof value !== 'string') return null;
	if (!value.startsWith('/') || value.startsWith('//')) return null;
	return value;
}

export const load: PageServerLoad = ({ locals, url }) => {
	if (locals.session.kind === 'authenticated') redirect(303, '/dashboard');
	const from = url.searchParams.get('from');
	return {
		reset: url.searchParams.get('reset') === '1',
		from: from !== null && from.startsWith('/') && !from.startsWith('//') ? from : null
	};
};

export const actions: Actions = {
	default: async ({ request, locals }) => {
		const form = await request.formData();
		const username = form_string(form, 'username');
		const password = form_string(form, 'password');
		const from = safe_from(form.get('from'));

		if (username === '' || password === '') {
			return fail(400, {
				username,
				from,
				error: 'Enter your username, email, or phone, and your password.'
			});
		}

		try {
			await locals.usecases.session.sign_in({ username, password });
		} catch (error) {
			const message = api_error_message(error, {
				fallback: 'Sign-in failed. Please try again.',
				unauthorized: is_unauthorized(error)
					? 'The login details you entered are incorrect.'
					: undefined,
				unreachable: 'The server could not be reached. Try again in a moment.'
			});
			return fail(is_unauthorized(error) ? 401 : 503, { username, from, error: message });
		}

		redirect(303, from ?? '/dashboard');
	}
};
