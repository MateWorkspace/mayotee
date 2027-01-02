import { describe, expect, it } from 'vitest';

import { CookieSessionStore } from './cookie';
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

describe('CookieSessionStore', () => {
	it('chunks and reads a token pair without exposing it to JavaScript', async () => {
		const jar = new MemoryCookieJar();
		const store = new CookieSessionStore(jar, true);
		const access_token = 'a'.repeat(7000);
		const refresh_token = 'b'.repeat(3500);

		await store.write({ access_token, refresh_token });

		expect(await store.read()).toEqual({ access_token, refresh_token });
		expect(jar.get('mayotee_access_count')).toBe('3');
		expect(jar.get('mayotee_refresh_count')).toBe('2');
	});

	it('treats incomplete chunks as a miss', async () => {
		const jar = new MemoryCookieJar();
		const store = new CookieSessionStore(jar, false);
		await store.write({ access_token: 'a'.repeat(7000), refresh_token: 'refresh' });
		jar.cookies.delete('mayotee_access_1');

		expect(await store.read()).toEqual({ access_token: null, refresh_token: 'refresh' });
	});

	it('rejects invalid tokens and clears every cookie', async () => {
		const jar = new MemoryCookieJar();
		const store = new CookieSessionStore(jar, true, 'custom');
		await expect(
			store.write({ access_token: 'bad token', refresh_token: 'refresh' })
		).rejects.toThrow();

		await store.write({ access_token: 'access', refresh_token: 'refresh' });
		store.mark_refreshed();
		expect(store.was_recently_refreshed()).toBe(true);

		await store.clear();
		expect(jar.getAll()).toEqual([]);
	});
});
