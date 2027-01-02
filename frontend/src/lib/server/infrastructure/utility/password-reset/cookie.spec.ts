import { describe, expect, it } from 'vitest';

import type { CookieJar, CookieOptions } from '../session/cookie';
import {
	clear_password_reset_cookie,
	read_password_reset_cookie,
	write_password_reset_cookie
} from './cookie';

class MemoryJar implements CookieJar {
	readonly values = new Map<string, string>();

	get(name: string): string | undefined {
		return this.values.get(name);
	}
	getAll(): { name: string; value: string }[] {
		return [...this.values].map(([name, value]) => ({ name, value }));
	}
	set(name: string, value: string, options: CookieOptions): void {
		if (options.maxAge === 0 || value === '') this.values.delete(name);
		else this.values.set(name, value);
	}
}

describe('password reset cookie', () => {
	it('round-trips the reset challenge and clears it', () => {
		const jar = new MemoryJar();
		const expires_at = new Date(Date.now() + 15 * 60_000).toISOString();
		write_password_reset_cookie(jar, true, {
			session_id: 'reset-1',
			email_hint: 'a***@example.test',
			expires_at,
			resend_at: Date.now() + 30_000
		});

		const read = read_password_reset_cookie(jar);
		expect(read).not.toBeNull();
		expect(read?.session_id).toBe('reset-1');
		expect(read?.email_hint).toBe('a***@example.test');
		expect(read?.expires_at).toBe(expires_at);
		expect(typeof read?.resend_at).toBe('number');

		clear_password_reset_cookie(jar, true);
		expect(read_password_reset_cookie(jar)).toBeNull();
	});

	it('treats malformed values as absent', () => {
		const jar = new MemoryJar();
		jar.set('mayotee_password_reset', encodeURIComponent('{"session_id":1}'), {
			httpOnly: true,
			secure: false,
			sameSite: 'lax',
			path: '/forgot-password'
		});
		expect(read_password_reset_cookie(jar)).toBeNull();
	});
});
