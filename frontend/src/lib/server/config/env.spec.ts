import { describe, expect, it } from 'vitest';

import packageJson from '../../../../package.json';
import { App } from './app';
import { buildEnv } from './env';
import { EnvValidationError } from '../domain/contracts/validator/env';

describe('App config', () => {
	it('reads the project name and version from package.json', () => {
		expect(App).toEqual({ name: packageJson.name, version: packageJson.version });
	});
});

describe('Env config', () => {
	it('applies typed defaults', () => {
		expect(buildEnv({})).toEqual({
			logger_format: 'plain',
			logger_level: 'INFO',
			api_http_base_url: 'http://127.0.0.1:8080',
			api_grpc_base_url: 'http://127.0.0.1:9090',
			redis_url: 'redis://127.0.0.1:6379',
			redis_password: null,
			redis_database: 0,
			session_cookie_secure: false,
			session_cookie_prefix: 'mayotee',
			session_namespace: 'mayotee:session',
			session_ttl_ms: 86400000
		});
	});

	it('normalizes configured base URLs and rejects invalid ones', () => {
		const env = buildEnv({
			MAYOTEE_FE_LOGGER_FORMAT: 'json',
			MAYOTEE_FE_LOGGER_LEVEL: 'DEBUG',
			MAYOTEE_FE_API_HTTP_BASE_URL: 'https://api.example.test/v1/',
			MAYOTEE_FE_API_GRPC_BASE_URL: 'https://api.example.test:9090/',
			MAYOTEE_FE_REDIS_URL: 'rediss://redis.example.test:6380/1',
			MAYOTEE_FE_REDIS_PASSWORD: 'secret',
			MAYOTEE_FE_REDIS_DATABASE: '3',
			MAYOTEE_FE_SESSION_COOKIE_SECURE: 'true',
			MAYOTEE_FE_SESSION_COOKIE_PREFIX: 'custom',
			MAYOTEE_FE_SESSION_NAMESPACE: 'sessions',
			MAYOTEE_FE_SESSION_TTL_MS: '60000'
		});
		expect(env).toEqual({
			logger_format: 'json',
			logger_level: 'DEBUG',
			api_http_base_url: 'https://api.example.test/v1',
			api_grpc_base_url: 'https://api.example.test:9090',
			redis_url: 'rediss://redis.example.test:6380/1',
			redis_password: 'secret',
			redis_database: 3,
			session_cookie_secure: true,
			session_cookie_prefix: 'custom',
			session_namespace: 'sessions',
			session_ttl_ms: 60000
		});
		expect(() => buildEnv({ MAYOTEE_FE_API_HTTP_BASE_URL: 'ftp://api.example.test' })).toThrow(
			EnvValidationError
		);
		expect(() => buildEnv({ MAYOTEE_FE_LOGGER_FORMAT: 'yaml' })).toThrow(EnvValidationError);
		expect(() => buildEnv({ MAYOTEE_FE_SESSION_COOKIE_SECURE: 'yes' })).toThrow(EnvValidationError);
		expect(() => buildEnv({ MAYOTEE_FE_SESSION_TTL_MS: '0' })).toThrow(EnvValidationError);
	});
});
