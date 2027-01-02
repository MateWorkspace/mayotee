import { redirect } from '@sveltejs/kit';
import type { Actions } from './$types';

export const actions: Actions = {
	default: async ({ locals }) => {
		await locals.usecases.session.sign_out();
		redirect(303, '/sign-in');
	}
};
