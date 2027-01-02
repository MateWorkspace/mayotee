import { randomBytes } from 'node:crypto';

import { createClient } from 'redis';

import type { SessionStore, StoredTokens } from '../../../domain/contracts/utility/session';
import type { CookieJar, CookieOptions } from './cookie';

/** Minimal Redis surface required by the session store. */
export interface RedisSessionClient {
	get(key: string): Promise<string | null>;
	set(key: string, value: string, options: { PX: number }): Promise<unknown>;
	del(key: string): Promise<unknown>;
}

export interface RedisConnectionOptions {
	readonly url: string;
	readonly password?: string | null;
	readonly database?: number;
}

export interface RedisSessionStoreOptions {
	readonly secure: boolean;
	readonly cookie_prefix?: string;
	readonly namespace: string;
	readonly ttl_ms: number;
}

const PREFIX_PATTERN = /^[A-Za-z0-9_-]+$/;
const TOKEN_PATTERN = /^[A-Za-z0-9_.-]+$/;
const SESSION_ID_PATTERN = /^[A-Za-z0-9_-]{16,128}$/;

/**
 * Opaque-id session store backed by Redis.
 *
 * The browser receives only a random session id in an `HttpOnly` cookie; the
 * token pair lives in Redis with a TTL so it can be revoked independently.
 */
export class RedisSessionStore implements SessionStore {
	private readonly jar: CookieJar;
	private readonly redis: RedisSessionClient;
	private readonly cookiePrefix: string;
	private readonly namespace: string;
	private readonly ttlMs: number;
	private readonly secure: boolean;

	constructor(jar: CookieJar, redis: RedisSessionClient, options: RedisSessionStoreOptions) {
		const cookiePrefix = options.cookie_prefix ?? 'mayotee';
		if (!PREFIX_PATTERN.test(cookiePrefix)) {
			throw new Error('session cookie prefix must contain only URL-safe characters');
		}
		const namespace = options.namespace.trim();
		if (namespace === '') {
			throw new Error('session Redis namespace must not be blank');
		}
		if (!Number.isSafeInteger(options.ttl_ms) || options.ttl_ms <= 0) {
			throw new Error('session TTL must be a positive integer');
		}

		this.jar = jar;
		this.redis = redis;
		this.cookiePrefix = cookiePrefix;
		this.namespace = namespace;
		this.ttlMs = options.ttl_ms;
		this.secure = options.secure;
	}

	async read(): Promise<StoredTokens> {
		const sessionId = this.sessionId();
		if (sessionId === null) {
			return emptyTokens();
		}

		const raw = await this.redis.get(this.key(sessionId));
		if (raw === null) {
			return emptyTokens();
		}
		try {
			const payload = JSON.parse(raw) as {
				access_token?: unknown;
				refresh_token?: unknown;
			};
			if (
				typeof payload.access_token === 'string' &&
				TOKEN_PATTERN.test(payload.access_token) &&
				typeof payload.refresh_token === 'string' &&
				TOKEN_PATTERN.test(payload.refresh_token)
			) {
				return {
					access_token: payload.access_token,
					refresh_token: payload.refresh_token
				};
			}
		} catch {
			// A malformed entry is treated as no session.
		}
		return emptyTokens();
	}

	async write(tokens: StoredTokens): Promise<void> {
		const { access_token, refresh_token } = tokens;
		if (access_token === null || refresh_token === null) {
			throw new Error('both tokens are required to write a session');
		}
		if (!TOKEN_PATTERN.test(access_token) || !TOKEN_PATTERN.test(refresh_token)) {
			throw new Error('token is not a base64url JWT');
		}

		const sessionId = this.sessionId() ?? randomBytes(32).toString('base64url');
		await this.redis.set(this.key(sessionId), JSON.stringify({ access_token, refresh_token }), {
			PX: this.ttlMs
		});
		this.jar.set(this.cookieName(), sessionId, {
			...this.options(),
			maxAge: Math.max(1, Math.ceil(this.ttlMs / 1000))
		});
	}

	async clear(): Promise<void> {
		const sessionId = this.sessionId();
		this.jar.set(this.cookieName(), '', { ...this.options(), maxAge: 0 });
		if (sessionId !== null) {
			await this.redis.del(this.key(sessionId));
		}
	}

	private sessionId(): string | null {
		const value = this.jar.get(this.cookieName());
		return value !== undefined && SESSION_ID_PATTERN.test(value) ? value : null;
	}

	private cookieName(): string {
		return `${this.cookiePrefix}_session`;
	}

	private key(sessionId: string): string {
		return `${this.namespace}:${sessionId}`;
	}

	private options(): CookieOptions {
		return { httpOnly: true, secure: this.secure, sameSite: 'lax', path: '/' };
	}
}

/** Connect a Redis client for the session store. */
export async function connectRedisSessionClient(
	options: RedisConnectionOptions
): Promise<RedisSessionClient> {
	const client = createClient({
		url: options.url,
		password: options.password ?? undefined,
		database: options.database,
		// Hostnames such as dodol.local can resolve to link-local IPv6 addresses
		// that containers cannot reach; prefer IPv4 explicitly.
		socket: { family: 4 }
	});
	await client.connect();
	return client;
}

function emptyTokens(): StoredTokens {
	return { access_token: null, refresh_token: null };
}
