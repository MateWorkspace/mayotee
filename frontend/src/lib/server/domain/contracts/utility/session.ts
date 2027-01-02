/**
 * Cookie-backed credential storage.
 *
 * Tokens never reach browser JavaScript: the store writes `HttpOnly` cookies from
 * the server, so a client-side compromise cannot read them.
 */
export interface SessionStore {
	read(): StoredTokens;

	/** Persist a rotated pair. Callers must validate before writing. */
	write(tokens: StoredTokens): void;

	/** Remove every cookie this store has written. */
	clear(): void;
}

export interface StoredTokens {
	readonly access_token: string | null;
	readonly refresh_token: string | null;
}
