import { fail, redirect } from '@sveltejs/kit';
import {
	clear_password_reset_cookie,
	read_password_reset_cookie,
	write_password_reset_cookie
} from '#lib/server/infrastructure/utility/password-reset';
import { ApiClientError } from '#lib/server/domain/models/error/api';
import { api_error_message, form_string } from '#lib/server/presentation';
import type { Actions, PageServerLoad } from './$types';

function reset_expired(error: unknown): boolean {
	return (
		error instanceof ApiClientError &&
		['PASSWORD_RESET_NOT_REQUESTED', 'PASSWORD_RESET_EXPIRED'].includes(error.code)
	);
}

export const load: PageServerLoad = ({ cookies }) => {
	const reset = read_password_reset_cookie(cookies);
	if (reset === null) redirect(303, '/forgot-password');
	return {
		challenge: {
			email_hint: reset.email_hint,
			expires_at: reset.expires_at,
			resend_at: reset.resend_at
		}
	};
};

export const actions: Actions = {
	resend: async ({ cookies, url, locals }) => {
		const reset = read_password_reset_cookie(cookies);
		if (reset === null) redirect(303, '/forgot-password');
		try {
			const challenge = await locals.usecases.api.auth.password_reset.resend({
				session_id: reset.session_id
			});
			const resend_at = Date.now() + challenge.resend_after_seconds * 1000;
			write_password_reset_cookie(cookies, url.protocol === 'https:', {
				session_id: challenge.session_id,
				email_hint: challenge.email_hint,
				expires_at: challenge.expires_at,
				resend_at
			});
			return {
				challenge: { email_hint: challenge.email_hint, expires_at: challenge.expires_at, resend_at }
			};
		} catch (error) {
			return fail(400, {
				error: api_error_message(error, {
					fallback: 'The reset code could not be handled. Please try again.'
				})
			});
		}
	},
	verify: async ({ request, cookies, url, locals }) => {
		const reset = read_password_reset_cookie(cookies);
		if (reset === null) redirect(303, '/forgot-password');
		const otp = form_string(await request.formData(), 'otp');
		if (otp === '') return fail(400, { error: 'Enter the 6-digit code.' });
		try {
			await locals.usecases.api.auth.password_reset.verify({ session_id: reset.session_id, otp });
		} catch (error) {
			if (reset_expired(error)) clear_password_reset_cookie(cookies, url.protocol === 'https:');
			return fail(400, {
				error: api_error_message(error, {
					fallback: 'The reset code could not be handled. Please try again.'
				})
			});
		}
		redirect(303, '/forgot-password/reset');
	}
};
