import type {
	AuthSessionApi,
	SessionUserResponse,
	SignInRequest
} from '../../domain/contracts/api/auth/session';
import type { ContextFactory } from '../../domain/contracts/utility/context';
import type { FlightGuard } from '../../domain/contracts/utility/flight';
import type { Logger } from '../../domain/contracts/utility/logger';
import type { SessionStore, StoredTokens } from '../../domain/contracts/utility/session';
import type { AppContext } from '../../domain/models/app/context';
import {
	has_any_permission,
	has_permissions,
	type Session,
	type SessionState
} from '../../domain/models/app/session';
import { ApiClientError } from '../../domain/models/error/api';
import { SessionError } from '../../domain/models/error/session';
import type { SessionContextUsecase } from '../../domain/usecases/session/context';
import type { SessionUsecase } from '../../domain/usecases/session/session';
import { logError } from '../shared/logging';
import { SessionContextCache } from './context';

/** Session lifecycle backed by API session calls and credential storage. */
export class SessionManagement implements SessionUsecase, SessionContextUsecase {
	private readonly client: AuthSessionApi;
	private readonly store: SessionStore;
	private readonly logger: Logger;
	private readonly flights: FlightGuard<SessionState>;
	private readonly cache: SessionContextCache;

	constructor(
		client: AuthSessionApi,
		store: SessionStore,
		factory: ContextFactory,
		logger: Logger,
		flights: FlightGuard<SessionState>
	) {
		this.client = client;
		this.store = store;
		this.logger = logger;
		this.flights = flights;
		this.cache = new SessionContextCache(factory);
	}

	context(): SessionContextUsecase {
		return this;
	}

	open(): AppContext {
		return this.cache.open();
	}

	async authenticated(): Promise<AppContext> {
		const current = this.cache.current();
		if (current !== null) {
			return current;
		}

		const state = await this.read();
		if (state.kind === 'authenticated') {
			const context = this.cache.current();
			if (context !== null) {
				return context;
			}
		}
		throw new SessionError(
			'AUTHENTICATION_REQUIRED',
			'Authentication is required for this operation.'
		);
	}

	async sign_in(input: SignInRequest): Promise<Session> {
		const TAG = 'application/session/session/sign_in';
		const context = this.cache.open();
		try {
			const response = await this.client.sign_in(context, input);
			await this.store.write({
				access_token: response.access_token,
				refresh_token: response.refresh_token
			});
			const session = session_from(response.user, response.permissions);
			this.cache.set_authenticated(session, response.access_token);
			this.logger.info(context, TAG, 'session started', { user_id: session.user.id });
			return session;
		} catch (error) {
			logError(this.logger, context, TAG, 'failed to sign in', error);
			throw error;
		}
	}

	async refresh(): Promise<Session | null> {
		const TAG = 'application/session/session/refresh';
		const context = this.cache.open();
		let tokens: StoredTokens;
		try {
			tokens = await this.store.read();
		} catch (error) {
			logError(this.logger, context, TAG, 'failed to read the refresh token', error);
			throw error;
		}

		if (tokens.refresh_token === null) {
			this.cache.clear();
			await this.clear_store(context, TAG, 'failed to clear the missing session');
			return null;
		}

		const state = await this.renew(context, tokens.refresh_token, TAG);
		return state.kind === 'authenticated' ? state.session : null;
	}

	async read(): Promise<SessionState> {
		const TAG = 'application/session/session/read';
		const openContext = this.cache.open();
		let tokens: StoredTokens;
		try {
			tokens = await this.store.read();
		} catch (error) {
			logError(this.logger, openContext, TAG, 'failed to read the session credentials', error);
			throw error;
		}

		if (tokens.access_token === null) {
			if (tokens.refresh_token === null) {
				this.cache.clear();
				return { kind: 'anonymous' };
			}
			return this.renew(openContext, tokens.refresh_token, TAG);
		}

		const context = this.cache.provisional(tokens.access_token);
		try {
			const response = await this.client.whoami(context);
			const session = session_from(response.user, response.permissions);
			this.cache.set_authenticated(session, tokens.access_token);
			return { kind: 'authenticated', session };
		} catch (error) {
			logError(this.logger, context, TAG, 'failed to read the session', error);
			if (!is_unauthorized(error)) {
				throw error;
			}
			if (tokens.refresh_token === null) {
				this.cache.clear();
				await this.clear_store(context, TAG, 'failed to clear the rejected session');
				return { kind: 'anonymous' };
			}
			return this.renew(openContext, tokens.refresh_token, TAG);
		}
	}

	async whoami(): Promise<Session> {
		const TAG = 'application/session/session/whoami';
		let context = this.cache.open();
		try {
			context = await this.authenticated();
			const accessToken = context.access_token;
			if (accessToken === undefined) {
				throw new SessionError(
					'AUTHENTICATION_REQUIRED',
					'Authentication is required for this operation.'
				);
			}
			const response = await this.client.whoami(context);
			const session = session_from(response.user, response.permissions);
			this.cache.set_authenticated(session, accessToken);
			return session;
		} catch (error) {
			logError(this.logger, context, TAG, 'failed to read the current session', error);
			throw error;
		}
	}

	async sign_out(): Promise<void> {
		const TAG = 'application/session/session/sign_out';
		const context = this.cache.open();
		try {
			this.cache.clear();
			await this.store.clear();
			this.logger.info(context, TAG, 'session signed out', undefined);
		} catch (error) {
			logError(this.logger, context, TAG, 'failed to sign out', error);
			throw error;
		}
	}

	async permissions(): Promise<readonly string[]> {
		const state = await this.read();
		return state.kind === 'authenticated' ? [...state.session.permissions] : [];
	}

	async has_permission(permission: string): Promise<boolean> {
		const state = await this.read();
		return state.kind === 'authenticated' && has_permissions(state.session, [permission]);
	}

	async has_any_permission(permissions: readonly string[]): Promise<boolean> {
		const state = await this.read();
		return state.kind === 'authenticated' && has_any_permission(state.session, permissions);
	}

	private renew(context: AppContext, refresh_token: string, tag: string): Promise<SessionState> {
		return this.flights.run(refresh_token, async () => {
			const session = await this.perform_refresh(context, refresh_token, tag);
			return session === null ? { kind: 'anonymous' } : { kind: 'authenticated', session };
		});
	}

	private async perform_refresh(
		context: AppContext,
		refresh_token: string,
		tag: string
	): Promise<Session | null> {
		try {
			const response = await this.client.refresh(context, { refresh_token });
			await this.store.write({
				access_token: response.access_token,
				refresh_token: response.refresh_token
			});
			const session = session_from(response.user, response.permissions);
			this.cache.set_authenticated(session, response.access_token);
			this.logger.info(context, tag, 'session renewed', { user_id: session.user.id });
			return session;
		} catch (error) {
			logError(this.logger, context, tag, 'failed to renew the session', error);
			if (!is_unauthorized(error)) {
				throw error;
			}
			this.cache.clear();
			await this.clear_store(context, tag, 'failed to clear the rejected session');
			return null;
		}
	}

	private async clear_store(context: AppContext, tag: string, message: string): Promise<void> {
		try {
			await this.store.clear();
		} catch (error) {
			logError(this.logger, context, tag, message, error);
			throw error;
		}
	}
}

function session_from(user: SessionUserResponse, permissions: readonly string[]): Session {
	return {
		user: {
			id: user.id,
			name: user.name,
			role_id: user.role_id,
			role_name: user.role_name,
			username: user.username,
			email: user.email
		},
		permissions: [...permissions]
	};
}

function is_unauthorized(error: unknown): boolean {
	if (!(error instanceof ApiClientError)) {
		return false;
	}
	if (error.status === 401) {
		return true;
	}
	return [
		'UNAUTHENTICATED',
		'AUTHENTICATION_REQUIRED',
		'ACCESS_TOKEN_INVALID',
		'REFRESH_TOKEN_INVALID',
		'REFRESH_TOKEN_EXPIRED',
		'ACCOUNT_UNAVAILABLE'
	].includes(error.code);
}
