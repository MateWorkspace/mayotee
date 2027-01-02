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
			api_grpc_base_url: 'http://127.0.0.1:9090'
		});
	});

	it('normalizes configured base URLs and rejects invalid ones', () => {
		const env = buildEnv({
			MAYOTEE_FE_LOGGER_FORMAT: 'json',
			MAYOTEE_FE_LOGGER_LEVEL: 'DEBUG',
			MAYOTEE_FE_API_HTTP_BASE_URL: 'https://api.example.test/v1/',
			MAYOTEE_FE_API_GRPC_BASE_URL: 'https://api.example.test:9090/'
		});
		expect(env).toEqual({
			logger_format: 'json',
			logger_level: 'DEBUG',
			api_http_base_url: 'https://api.example.test/v1',
			api_grpc_base_url: 'https://api.example.test:9090'
		});

		expect(() => buildEnv({ MAYOTEE_FE_API_HTTP_BASE_URL: 'ftp://api.example.test' })).toThrow(
			EnvValidationError
		);
		expect(() => buildEnv({ MAYOTEE_FE_LOGGER_FORMAT: 'yaml' })).toThrow(EnvValidationError);
	});
});
