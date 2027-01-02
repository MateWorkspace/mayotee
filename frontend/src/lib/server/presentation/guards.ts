import { error, redirect } from '@sveltejs/kit';
import type { Session } from '../domain/models/app/session';
import type { RequestUsecases } from '../composition/application';
import { has_permissions } from '../domain/models/app/session';

export interface RouteSession {
	readonly session: Session;
	readonly usecases: RequestUsecases;
}

export function require_session(locals: App.Locals): RouteSession {
	if (locals.session.kind !== 'authenticated') {
		error(401, 'You must be signed in.');
	}
	return { session: locals.session.session, usecases: locals.usecases };
}

export function require_permission(
	session: Session,
	permission: string,
	message = 'Your role may not view this page.'
): void {
	if (!has_permissions(session, [permission])) {
		error(403, message);
	}
}

export function sign_in_redirect(pathname: string, search: string): never {
	const target = `${pathname}${search}`;
	redirect(303, `/sign-in?from=${encodeURIComponent(target)}`);
}
