import { fail, redirect } from '@sveltejs/kit';
import {
	clear_password_reset_cookie,
	read_password_reset_cookie
} from '#lib/server/infrastructure/utility/password-reset';
import { ApiClientError } from '#lib/server/domain/models/error/api';
import { api_error_message, form_string } from '#lib/server/presentation';
import type { Actions, PageServerLoad } from './$types';

const EXPIRED_CODES = [
	'PASSWORD_RESET_NOT_VERIFIED',
	'PASSWORD_RESET_EXPIRED',
	'PASSWORD_RESET_NOT_REQUESTED'
];

export const load: PageServerLoad = ({ cookies }) => {
	const reset = read_password_reset_cookie(cookies);
	if (reset === null) redirect(303, '/forgot-password');
	return { email_hint: reset.email_hint };
};

export const actions: Actions = {
	default: async ({ request, cookies, url, locals }) => {
		const reset = read_password_reset_cookie(cookies);
		if (reset === null) redirect(303, '/forgot-password');
		const form = await request.formData();
		const new_password = form_string(form, 'new_password');
		const confirmation = form_string(form, 'confirmation');
		if (new_password !== confirmation)
			return fail(400, { error: 'The new password and its confirmation do not match.' });
		if (new_password === '') return fail(400, { error: 'Enter a new password.' });
		try {
			await locals.usecases.api.auth.password_reset.complete({
				session_id: reset.session_id,
				new_password
			});
		} catch (error) {
			if (error instanceof ApiClientError && EXPIRED_CODES.includes(error.code))
				clear_password_reset_cookie(cookies, url.protocol === 'https:');
			return fail(400, {
				error: api_error_message(error, {
					fallback: 'The new password could not be saved. Please try again.'
				})
			});
		}
		clear_password_reset_cookie(cookies, url.protocol === 'https:');
		redirect(303, '/sign-in?reset=1');
	}
};
