import { error, fail } from '@sveltejs/kit';
import {
	api_error_message,
	form_string,
	is_unauthorized,
	require_session
} from '#lib/server/presentation';
import type { Actions, PageServerLoad } from './$types';

const MAX_AVATAR_BYTES = 5 * 1024 * 1024;

export const load: PageServerLoad = async ({ locals }) => {
	const { usecases } = require_session(locals);
	try {
		return { account: await usecases.api.profile.account.get() };
	} catch (cause) {
		if (is_unauthorized(cause)) error(401, 'Your session is no longer valid.');
		error(502, 'Your account could not be loaded. Try again in a moment.');
	}
};

function message(cause: unknown, action: 'update' | 'avatar' | 'remove' | 'verification'): string {
	return api_error_message(cause, {
		fallback:
			action === 'avatar'
				? 'The picture could not be saved.'
				: action === 'remove'
					? 'The picture could not be removed.'
					: action === 'verification'
						? 'The verification request could not be completed. Please try again.'
						: 'The change could not be saved.',
		conflict: 'That username or email is already in use.',
		unreachable: 'The API could not be reached. Try again in a moment.',
		invalid: (value) => value || 'Check the fields and try again.'
	});
}

export const actions: Actions = {
	update: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const name = form_string(form, 'name');
		const username = form_string(form, 'username');
		const email = form_string(form, 'email');
		try {
			await usecases.api.profile.account.update({
				name: name === '' ? undefined : name,
				bio: form_string(form, 'bio'),
				username: username === '' ? undefined : username,
				email: email === '' ? undefined : email,
				clear_email: email === ''
			});
		} catch (cause) {
			return fail(400, { error: message(cause, 'update') });
		}
		return { message: 'Account updated.' };
	},
	avatar: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const file = (await request.formData()).get('avatar');
		if (!(file instanceof File) || file.size === 0)
			return fail(400, { error: 'Choose a picture to upload.' });
		if (file.size > MAX_AVATAR_BYTES)
			return fail(400, { error: 'Use a JPEG or PNG image up to 5 MB.' });
		try {
			await usecases.api.profile.avatar.upload({
				content: new Uint8Array(await file.arrayBuffer()),
				content_type: file.type || 'image/jpeg'
			});
		} catch (cause) {
			return fail(400, { error: message(cause, 'avatar') });
		}
		return { message: 'Picture updated.' };
	},
	password: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const current_password = form_string(form, 'current_password');
		const new_password = form_string(form, 'new_password');
		const confirmation = form_string(form, 'confirmation');
		if (new_password !== confirmation)
			return fail(400, { error: 'The new password and its confirmation do not match.' });
		try {
			await usecases.api.profile.password.change({ current_password, new_password });
		} catch (cause) {
			return fail(400, { error: message(cause, 'update') });
		}
		return { message: 'Password changed.' };
	},
	removeAvatar: async ({ locals }) => {
		const { usecases } = require_session(locals);
		try {
			await usecases.api.profile.avatar.remove();
		} catch (cause) {
			return fail(400, { error: message(cause, 'remove') });
		}
		return { message: 'Picture removed.' };
	},
	sendEmailVerification: async ({ locals }) => {
		const { usecases } = require_session(locals);
		try {
			return { challenge: await usecases.api.profile.email_verify.send() };
		} catch (cause) {
			return fail(400, { error: message(cause, 'verification') });
		}
	},
	verifyEmail: async ({ request, locals }) => {
		const { usecases } = require_session(locals);
		const form = await request.formData();
		const session_id = form_string(form, 'session_id');
		const otp = form_string(form, 'otp');
		if (session_id === '' || otp === '') return fail(400, { error: 'Enter the 6-digit code.' });
		try {
			await usecases.api.profile.email_verify.verify({ session_id, otp });
		} catch (cause) {
			return fail(400, { error: message(cause, 'verification') });
		}
		return { message: 'Email verified.' };
	}
};
