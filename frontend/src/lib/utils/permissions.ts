/** Serializable session shape exposed to Svelte components. */
export interface SessionView {
	readonly user: {
		readonly id: number;
		readonly name: string;
		readonly role_id: number;
		readonly role_name: string;
		readonly username: string | null;
		readonly email: string | null;
	};
	readonly permissions: readonly string[];
}

export function has_permissions(session: SessionView, required: readonly string[]): boolean {
	if (required.length === 0) return false;
	const granted = new Set(session.permissions);
	return required.every((permission) => granted.has(permission));
}

export function has_any_permission(session: SessionView, any: readonly string[]): boolean {
	if (any.length === 0) return false;
	const granted = new Set(session.permissions);
	return any.some((permission) => granted.has(permission));
}
