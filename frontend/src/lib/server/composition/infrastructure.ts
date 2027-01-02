import type { Api } from '../domain/contracts/api';
import type { ContextFactory } from '../domain/contracts/utility/context';
import type { Logger } from '../domain/contracts/utility/logger';
import type { SessionStore } from '../domain/contracts/utility/session';
import type { ApiTransport } from '../domain/models/app/env';
import { GrpcAdminApiKeyApi, HttpAdminApiKeyApi } from '../infrastructure/api/admin/api-key';
import {
	GrpcAdminPermissionApi,
	HttpAdminPermissionApi
} from '../infrastructure/api/admin/permission';
import { GrpcAdminRoleApi, HttpAdminRoleApi } from '../infrastructure/api/admin/role';
import {
	GrpcAdminRolePermissionApi,
	HttpAdminRolePermissionApi
} from '../infrastructure/api/admin/role-permission';
import { GrpcAdminUserApi, HttpAdminUserApi } from '../infrastructure/api/admin/user';
import {
	GrpcAuthPasswordResetApi,
	HttpAuthPasswordResetApi
} from '../infrastructure/api/auth/password-reset';
import { GrpcAuthSessionApi, HttpAuthSessionApi } from '../infrastructure/api/auth/session';
import {
	GrpcProfileAccountApi,
	HttpProfileAccountApi
} from '../infrastructure/api/profile/account';
import { GrpcProfileApiKeyApi, HttpProfileApiKeyApi } from '../infrastructure/api/profile/api-key';
import { GrpcProfileAvatarApi, HttpProfileAvatarApi } from '../infrastructure/api/profile/avatar';
import {
	GrpcProfileEmailVerificationApi,
	HttpProfileEmailVerificationApi
} from '../infrastructure/api/profile/email-verify';
import {
	GrpcProfilePasswordApi,
	HttpProfilePasswordApi
} from '../infrastructure/api/profile/password';
import { GrpcClient, HttpClient } from '../infrastructure/api/shared';
import { GrpcVersionApi, HttpVersionApi } from '../infrastructure/api/version/info';
import { UuidContextFactory } from '../infrastructure/utility/context';
import { ConsoleLogger } from '../infrastructure/utility/logger';
import type { CookieJar } from '../infrastructure/utility/session/cookie';
import { CookieSessionStore } from '../infrastructure/utility/session/cookie';
import { RedisSessionStore } from '../infrastructure/utility/session/redis';
import type { Drivers } from './driver';

export interface Infrastructure {
	readonly logger: Logger;
	readonly context: ContextFactory;
	readonly api: Api;
	readonly session_store: (jar: CookieJar) => SessionStore;
}

export function buildInfrastructure(drivers: Drivers): Infrastructure {
	const env = drivers.env;
	const logger = new ConsoleLogger(env.logger_format, env.logger_level);
	const baseUrl = resolveApiBaseUrl(env.api_transport, env.api_base_url);
	const api = buildApi(env.api_transport, baseUrl, logger);

	return Object.freeze({
		logger,
		context: new UuidContextFactory(),
		api,
		session_store: (jar: CookieJar): SessionStore => {
			switch (env.session_store) {
				case 'cookie':
					return new CookieSessionStore(jar, env.session_cookie_secure, env.session_cookie_prefix);
				case 'redis':
					if (drivers.redis === null) {
						throw new Error('Redis session store selected without a connected Redis driver');
					}
					return new RedisSessionStore(jar, drivers.redis, {
						secure: env.session_cookie_secure,
						cookie_prefix: env.session_cookie_prefix,
						namespace: env.session_namespace,
						ttl_ms: env.session_ttl_ms
					});
			}
		}
	});
}

export let infrastructure: Infrastructure;

export function initializeInfrastructure(drivers: Drivers): Infrastructure {
	infrastructure = buildInfrastructure(drivers);
	return infrastructure;
}

function buildApi(transport: ApiTransport, baseUrl: string, logger: Logger): Api {
	switch (transport) {
		case 'http': {
			const http = new HttpClient(baseUrl);
			return Object.freeze({
				version: new HttpVersionApi(http, logger),
				auth: Object.freeze({
					session: new HttpAuthSessionApi(http, logger),
					password_reset: new HttpAuthPasswordResetApi(http, logger)
				}),
				profile: Object.freeze({
					account: new HttpProfileAccountApi(http, logger),
					password: new HttpProfilePasswordApi(http, logger),
					avatar: new HttpProfileAvatarApi(http, logger),
					email_verify: new HttpProfileEmailVerificationApi(http, logger),
					api_key: new HttpProfileApiKeyApi(http, logger)
				}),
				admin: Object.freeze({
					user: new HttpAdminUserApi(http, logger),
					role: new HttpAdminRoleApi(http, logger),
					role_permission: new HttpAdminRolePermissionApi(http, logger),
					permission: new HttpAdminPermissionApi(http, logger),
					api_key: new HttpAdminApiKeyApi(http, logger)
				})
			});
		}
		case 'grpc': {
			const grpc = new GrpcClient(baseUrl);
			return Object.freeze({
				version: new GrpcVersionApi(grpc, logger),
				auth: Object.freeze({
					session: new GrpcAuthSessionApi(grpc, logger),
					password_reset: new GrpcAuthPasswordResetApi(grpc, logger)
				}),
				profile: Object.freeze({
					account: new GrpcProfileAccountApi(grpc, logger),
					password: new GrpcProfilePasswordApi(grpc, logger),
					avatar: new GrpcProfileAvatarApi(grpc, logger),
					email_verify: new GrpcProfileEmailVerificationApi(grpc, logger),
					api_key: new GrpcProfileApiKeyApi(grpc, logger)
				}),
				admin: Object.freeze({
					user: new GrpcAdminUserApi(grpc, logger),
					role: new GrpcAdminRoleApi(grpc, logger),
					role_permission: new GrpcAdminRolePermissionApi(grpc, logger),
					permission: new GrpcAdminPermissionApi(grpc, logger),
					api_key: new GrpcAdminApiKeyApi(grpc, logger)
				})
			});
		}
	}
}

function resolveApiBaseUrl(transport: ApiTransport, value: string): string {
	const trimmed = value.trim();
	const raw =
		trimmed === ''
			? transport === 'grpc'
				? 'http://127.0.0.1:9090'
				: 'http://127.0.0.1:8080'
			: trimmed;
	const url = new URL(raw);
	if (url.protocol === 'grpc:') {
		url.protocol = 'http:';
	} else if (url.protocol === 'grpcs:') {
		url.protocol = 'https:';
	}
	url.pathname = url.pathname.replace(/\/+$/, '');
	return url.href.replace(/\/$/, '');
}
