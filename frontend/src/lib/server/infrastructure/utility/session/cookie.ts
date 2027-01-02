import type { SessionStore, StoredTokens } from '../../../domain/contracts/utility/session';

/** Minimal cookie surface, satisfied by SvelteKit's `cookies`. */
export interface CookieJar {
	get(name: string): string | undefined;
	getAll(): { name: string; value: string }[];
	set(name: string, value: string, options: CookieOptions): void;
}

export interface CookieOptions {
	httpOnly: boolean;
	secure: boolean;
	sameSite: 'lax';
	path: string;
	expires?: Date;
	maxAge?: number;
}

/**
 * Cookies hold roughly 4 KB each, so each token is split into chunks with a
 * manifest recording how many were written.
 */
const CHUNK_SIZE = 3000;
const MAX_CHUNKS = 4;

/** A token this store will accept: base64url JWT segments only. */
const TOKEN_PATTERN = /^[A-Za-z0-9_.-]+$/;
const PREFIX_PATTERN = /^[A-Za-z0-9_-]+$/;

type TokenKind = 'access' | 'refresh';

/**
 * HttpOnly cookie storage for the token pair.
 *
 * `Secure` is configured rather than assumed so local development over plain HTTP
 * still works. Nothing here decodes or validates a token: Mayotee is the only
 * thing that authenticates one.
 */
export class CookieSessionStore implements SessionStore {
	private readonly jar: CookieJar;
	private readonly secure: boolean;
	private readonly prefix: string;

	constructor(jar: CookieJar, secure: boolean, prefix = 'mayotee') {
		if (!PREFIX_PATTERN.test(prefix)) {
			throw new Error('session cookie prefix must contain only URL-safe characters');
		}
		this.jar = jar;
		this.secure = secure;
		this.prefix = prefix;
	}

	read(): Promise<StoredTokens> {
		return Promise.resolve({
			access_token: this.readToken('access'),
			refresh_token: this.readToken('refresh')
		});
	}

	async write(tokens: StoredTokens): Promise<void> {
		const { access_token, refresh_token } = tokens;
		if (access_token === null || refresh_token === null) {
			throw new Error('both tokens are required to write a session');
		}
		if (!TOKEN_PATTERN.test(access_token) || !TOKEN_PATTERN.test(refresh_token)) {
			throw new Error('token is not a base64url JWT');
		}

		const accessChunks = chunk(access_token);
		const refreshChunks = chunk(refresh_token);
		if (accessChunks.length > MAX_CHUNKS || refreshChunks.length > MAX_CHUNKS) {
			throw new Error('token exceeds cookie capacity');
		}

		// Validate everything before touching any cookie.
		await this.clear();
		accessChunks.forEach((value, index) =>
			this.jar.set(this.chunkName('access', index), value, this.options())
		);
		refreshChunks.forEach((value, index) =>
			this.jar.set(this.chunkName('refresh', index), value, this.options())
		);

		// Write the chunk cookies before their manifests so a partial write is a miss.
		this.jar.set(this.manifestName('access'), String(accessChunks.length), this.options());
		this.jar.set(this.manifestName('refresh'), String(refreshChunks.length), this.options());
	}

	clear(): Promise<void> {
		const names = new Set<string>([
			this.manifestName('access'),
			this.manifestName('refresh'),
			this.refreshedAtName()
		]);
		for (let index = 0; index < MAX_CHUNKS; index += 1) {
			names.add(this.chunkName('access', index));
			names.add(this.chunkName('refresh', index));
		}
		for (const { name } of this.jar.getAll()) {
			if (this.isSessionCookie(name)) {
				names.add(name);
			}
		}
		for (const name of names) {
			this.jar.set(name, '', { ...this.options(), maxAge: 0 });
		}
		return Promise.resolve();
	}

	/** Records that a refresh just happened, to break redirect loops. */
	mark_refreshed(): void {
		this.jar.set(this.refreshedAtName(), String(Date.now()), {
			...this.options(),
			maxAge: 30
		});
	}

	/** True when a refresh happened within the guard window. */
	was_recently_refreshed(): boolean {
		const at = Number(this.jar.get(this.refreshedAtName()));
		return Number.isFinite(at) && at > Date.now() - 30_000 && at <= Date.now();
	}

	private readToken(kind: TokenKind): string | null {
		const count = this.jar.get(this.manifestName(kind));
		if (count === undefined || !/^[1-4]$/.test(count)) {
			return null;
		}

		const chunks = Array.from({ length: Number(count) }, (_, index) =>
			this.jar.get(this.chunkName(kind, index))
		);

		// Every chunk before the last must be full, so a truncated cookie set is a
		// miss rather than a silently shortened token.
		const complete = chunks.every(
			(chunk, index) =>
				chunk !== undefined &&
				chunk.length <= CHUNK_SIZE &&
				(index === chunks.length - 1 || chunk.length === CHUNK_SIZE)
		);
		if (!complete) {
			return null;
		}

		return this.validToken(chunks.join(''));
	}

	private validToken(value: string | undefined): string | null {
		return value !== undefined && value.length > 0 && TOKEN_PATTERN.test(value) ? value : null;
	}

	private manifestName(kind: TokenKind): string {
		return `${this.prefix}_${kind}_count`;
	}

	private chunkName(kind: TokenKind, index: number): string {
		return `${this.prefix}_${kind}_${index}`;
	}

	private refreshedAtName(): string {
		return `${this.prefix}_refreshed_at`;
	}

	private isSessionCookie(name: string): boolean {
		return (
			name.startsWith(`${this.prefix}_`) &&
			/^_(access|refresh)_\d+$/.test(name.slice(this.prefix.length))
		);
	}

	private options(): CookieOptions {
		return { httpOnly: true, secure: this.secure, sameSite: 'lax', path: '/' };
	}
}

function chunk(value: string): string[] {
	const chunks: string[] = [];
	for (let index = 0; index < value.length; index += CHUNK_SIZE) {
		chunks.push(value.slice(index, index + CHUNK_SIZE));
	}
	return chunks;
}
