/**
 * Server-side credential storage.
 *
 * Tokens never reach browser JavaScript: cookie-backed stores write `HttpOnly`
 * cookies from the server, and Redis-backed stores keep the tokens in Redis while
 * only an opaque session id is stored in the cookie.
 */
export interface SessionStore {
	read(): Promise<StoredTokens>;

	/** Persist a rotated pair. Callers must validate before writing. */
	write(tokens: StoredTokens): Promise<void>;

	/** Remove the stored credentials. */
	clear(): Promise<void>;
}

export interface StoredTokens {
	readonly access_token: string | null;
	readonly refresh_token: string | null;
}
