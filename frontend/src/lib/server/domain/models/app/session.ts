/** A resolved session: who the caller is and what Mayotee lets them do. */
export interface Session {
	readonly user: SessionUser;
	/** Effective permission slugs resolved by Mayotee. */
	readonly permissions: readonly string[];
}

export interface SessionUser {
	readonly id: number;
	readonly name: string;
	readonly role_id: number;
	readonly role_name: string;
	readonly username: string | null;
	readonly email: string | null;
}

/**
 * What the request pipeline resolves before any Svelte page or action runs.
 *
 * `refresh` means credentials exist but no usable access token does.
 * `anonymous` means there is nothing to renew.
 */
export type SessionState =
	| { readonly kind: 'anonymous' }
	| { readonly kind: 'refresh' }
	| { readonly kind: 'authenticated'; readonly session: Session };

/** True when the session holds every listed permission. */
export function has_permissions(session: Session, required: readonly string[]): boolean {
	if (required.length === 0) {
		return false;
	}
	const granted = new Set(session.permissions);
	return required.every((permission) => granted.has(permission));
}

/** True when the session holds at least one listed permission. */
export function has_any_permission(session: Session, any: readonly string[]): boolean {
	if (any.length === 0) {
		return false;
	}
	const granted = new Set(session.permissions);
	return any.some((permission) => granted.has(permission));
}
