import { describe, expect, it } from 'vitest';

import { RedisSessionStore } from './redis';
import type { RedisSessionClient } from './redis';
import type { CookieJar, CookieOptions } from './cookie';

class MemoryCookieJar implements CookieJar {
	readonly cookies = new Map<string, string>();

	get(name: string): string | undefined {
		return this.cookies.get(name);
	}

	getAll(): { name: string; value: string }[] {
		return [...this.cookies].map(([name, value]) => ({ name, value }));
	}

	set(name: string, value: string, options: CookieOptions): void {
		if (options.maxAge === 0 || value === '') {
			this.cookies.delete(name);
			return;
		}
		this.cookies.set(name, value);
	}
}

class MemoryRedis implements RedisSessionClient {
	readonly values = new Map<string, string>();
	lastTtl: number | undefined;

	get(key: string): Promise<string | null> {
		return Promise.resolve(this.values.get(key) ?? null);
	}

	set(key: string, value: string, options: { PX: number }): Promise<unknown> {
		this.values.set(key, value);
		this.lastTtl = options.PX;
		return Promise.resolve('OK');
	}

	del(key: string): Promise<unknown> {
		return Promise.resolve(this.values.delete(key) ? 1 : 0);
	}
}

describe('RedisSessionStore', () => {
	it('stores tokens in Redis and only an opaque id in the cookie', async () => {
		const jar = new MemoryCookieJar();
		const redis = new MemoryRedis();
		const store = new RedisSessionStore(jar, redis, {
			secure: true,
			namespace: 'mayotee:session',
			ttl_ms: 60_000
		});

		await store.write({ access_token: 'access-token', refresh_token: 'refresh-token' });

		expect(await store.read()).toEqual({
			access_token: 'access-token',
			refresh_token: 'refresh-token'
		});
		expect(redis.lastTtl).toBe(60_000);
		const cookieValue = jar.get('mayotee_session');
		expect(cookieValue).toBeDefined();
		expect(cookieValue).not.toContain('access-token');
	});

	it('returns empty tokens when Redis has no entry and clears both stores', async () => {
		const jar = new MemoryCookieJar();
		const redis = new MemoryRedis();
		const store = new RedisSessionStore(jar, redis, {
			secure: false,
			namespace: 'mayotee:session',
			ttl_ms: 60_000
		});

		await store.write({ access_token: 'access', refresh_token: 'refresh' });
		await store.clear();

		expect(redis.values.size).toBe(0);
		expect(jar.getAll()).toEqual([]);
		expect(await store.read()).toEqual({ access_token: null, refresh_token: null });
	});
});
