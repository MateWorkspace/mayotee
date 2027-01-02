import type { CookieJar } from '../session/cookie';

const COOKIE = 'mayotee_password_reset';

export interface PasswordResetCookie {
	readonly session_id: string;
	readonly email_hint: string;
	readonly expires_at: string;
	readonly resend_at: number;
}

export function read_password_reset_cookie(jar: CookieJar): PasswordResetCookie | null {
	const raw = jar.get(COOKIE);
	if (raw === undefined) return null;
	try {
		const value = JSON.parse(decodeURIComponent(raw)) as Partial<PasswordResetCookie>;
		if (
			typeof value.session_id !== 'string' ||
			value.session_id === '' ||
			typeof value.email_hint !== 'string' ||
			typeof value.expires_at !== 'string' ||
			typeof value.resend_at !== 'number' ||
			!Number.isFinite(value.resend_at)
		)
			return null;
		return {
			session_id: value.session_id,
			email_hint: value.email_hint,
			expires_at: value.expires_at,
			resend_at: value.resend_at
		};
	} catch {
		return null;
	}
}

export function write_password_reset_cookie(
	jar: CookieJar,
	secure: boolean,
	value: PasswordResetCookie
): void {
	const expiry = Date.parse(value.expires_at);
	const maxAge = Number.isFinite(expiry)
		? Math.max(60, Math.ceil((expiry - Date.now()) / 1000))
		: 900;
	jar.set(COOKIE, encodeURIComponent(JSON.stringify(value)), {
		httpOnly: true,
		secure,
		sameSite: 'lax',
		path: '/forgot-password',
		maxAge
	});
}

export function clear_password_reset_cookie(jar: CookieJar, secure: boolean): void {
	jar.set(COOKIE, '', {
		httpOnly: true,
		secure,
		sameSite: 'lax',
		path: '/forgot-password',
		maxAge: 0
	});
}
