import { describe, expect, it } from 'vitest';

import type { AuthSessionApi, SessionUserResponse } from '../../domain/contracts/api/auth/session';
import type { ContextFactory } from '../../domain/contracts/utility/context';
import type { Logger } from '../../domain/contracts/utility/logger';
import type { SessionStore, StoredTokens } from '../../domain/contracts/utility/session';
import type { AppContext } from '../../domain/models/app/context';
import { ApiClientError } from '../../domain/models/error/api';
import { SessionError } from '../../domain/models/error/session';
import type { Level, Meta } from '../../domain/models/logger';
import { PromiseFlightGuard } from '../../infrastructure/utility/session/flight';
import { SessionManagement } from './session';

type Logged = { level: Level; tag: string; message: string; meta?: Meta };

class RecordingLogger implements Logger {
	readonly calls: Logged[] = [];

	log(_context: AppContext, level: Level, tag: string, message: string, meta?: Meta): void {
		this.calls.push({ level, tag, message, meta });
	}
	error(_context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(_context, 'ERROR', tag, message, meta);
	}
	warn(_context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(_context, 'WARN', tag, message, meta);
	}
	info(_context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(_context, 'INFO', tag, message, meta);
	}
	debug(_context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(_context, 'DEBUG', tag, message, meta);
	}
}

class FakeFactory implements ContextFactory {
	create(actor?: string, access_token?: string, permissions: readonly string[] = []): AppContext {
		return {
			actor,
			requestId: null,
			traceId: 'trace',
			access_token,
			permissions: [...permissions]
		};
	}

	create_with_request(
		actor?: string,
		access_token?: string,
		permissions: readonly string[] = []
	): AppContext {
		return { ...this.create(actor, access_token, permissions), requestId: 'request' };
	}
}

class FakeStore implements SessionStore {
	tokens: StoredTokens = { access_token: null, refresh_token: null };

	read(): Promise<StoredTokens> {
		return Promise.resolve(this.tokens);
	}

	write(tokens: StoredTokens): Promise<void> {
		this.tokens = tokens;
		return Promise.resolve();
	}

	clear(): Promise<void> {
		this.tokens = { access_token: null, refresh_token: null };
		return Promise.resolve();
	}
}

const user: SessionUserResponse = {
	id: 7,
	name: 'Ada',
	role_id: 3,
	role_name: 'Administrator',
	username: 'ada',
	email: 'ada@example.test'
};

class FakeSessionApi implements AuthSessionApi {
	sign_in_result = {
		access_token: 'access-1',
		refresh_token: 'refresh-1',
		user,
		permissions: ['user:list']
	};
	whoami_result = { user, permissions: ['user:list'] };
	refresh_error: Error | null = null;

	sign_in(): Promise<typeof this.sign_in_result> {
		return Promise.resolve(this.sign_in_result);
	}

	refresh() {
		if (this.refresh_error !== null) {
			return Promise.reject(this.refresh_error);
		}
		return Promise.resolve({
			access_token: 'access-2',
			refresh_token: 'refresh-2',
			user,
			permissions: ['user:list']
		});
	}

	whoami() {
		return Promise.resolve(this.whoami_result);
	}
}

function createSession(
	client = new FakeSessionApi(),
	store = new FakeStore(),
	logger = new RecordingLogger()
) {
	return {
		session: new SessionManagement(
			client,
			store,
			new FakeFactory(),
			logger,
			new PromiseFlightGuard()
		),
		client,
		store,
		logger
	};
}

describe('SessionManagement', () => {
	it('signs in, stores tokens, caches the authenticated context, and logs success', async () => {
		const { session, store, logger } = createSession();

		const result = await session.sign_in({ username: 'ada', password: 'secret' });

		expect(result.user.name).toBe('Ada');
		expect(store.tokens).toEqual({ access_token: 'access-1', refresh_token: 'refresh-1' });
		const context = await session.authenticated();
		expect(context.actor).toBe('Ada');
		expect(context.access_token).toBe('access-1');
		expect(context.permissions).toEqual(['user:list']);
		expect(
			logger.calls.some((call) => call.level === 'INFO' && call.tag.endsWith('/sign_in'))
		).toBe(true);
	});

	it('resolves whoami and exposes session permissions', async () => {
		const { session, store } = createSession();
		store.tokens = { access_token: 'access-1', refresh_token: 'refresh-1' };

		const state = await session.read();

		expect(state).toEqual({
			kind: 'authenticated',
			session: { user: { ...user }, permissions: ['user:list'] }
		});
		expect(await session.permissions()).toEqual(['user:list']);
		expect(await session.has_permission('user:list')).toBe(true);
		expect(await session.has_any_permission(['role:list', 'user:list'])).toBe(true);
	});

	it('clears credentials and logs when the refresh token is rejected', async () => {
		const { session, client, store, logger } = createSession();
		store.tokens = { access_token: null, refresh_token: 'refresh-1' };
		client.refresh_error = new ApiClientError('Refresh expired', {
			code: 'REFRESH_TOKEN_EXPIRED',
			status: 401
		});

		expect(await session.refresh()).toBeNull();
		expect(store.tokens).toEqual({ access_token: null, refresh_token: null });
		expect(logger.calls.some((call) => call.level === 'ERROR')).toBe(true);
		await expect(session.authenticated()).rejects.toBeInstanceOf(SessionError);
	});

	it('clears the local session on sign-out without contacting the API', async () => {
		const { session, client, store, logger } = createSession();
		store.tokens = { access_token: 'access-1', refresh_token: 'refresh-1' };
		await session.read();
		await session.sign_out();

		expect(store.tokens).toEqual({ access_token: null, refresh_token: null });
		expect(client.sign_in_result.user.name).toBe('Ada');
		expect(
			logger.calls.some((call) => call.level === 'INFO' && call.tag.endsWith('/sign_out'))
		).toBe(true);
		await expect(session.authenticated()).rejects.toBeInstanceOf(SessionError);
	});
});
