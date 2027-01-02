import { fail, redirect } from '@sveltejs/kit';
import { write_password_reset_cookie } from '#lib/server/infrastructure/utility/password-reset';
import { api_error_message, form_string } from '#lib/server/presentation';
import type { Actions } from './$types';

export const actions: Actions = {
	default: async ({ request, cookies, url, locals }) => {
		const form = await request.formData();
		const identifier = form_string(form, 'identifier');
		if (identifier === '') return fail(400, { identifier, error: 'Enter your username or email.' });
		try {
			const challenge = await locals.usecases.api.auth.password_reset.request({ identifier });
			write_password_reset_cookie(cookies, url.protocol === 'https:', {
				session_id: challenge.session_id,
				email_hint: challenge.email_hint,
				expires_at: challenge.expires_at,
				resend_at: Date.now() + challenge.resend_after_seconds * 1000
			});
		} catch (error) {
			return fail(400, {
				identifier,
				error: api_error_message(error, {
					fallback: 'The password reset could not be started. Please try again.'
				})
			});
		}
		redirect(303, '/forgot-password/verify');
	}
};
