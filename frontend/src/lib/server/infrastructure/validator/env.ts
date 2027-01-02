import { EnvValidationError, type EnvValidator } from '../../domain/contracts/validator/env';
import type { ApiTransport, Env, SessionStoreBackend } from '../../domain/models/app/env';
import { Format } from '../../domain/models/logger/format';
import { Level } from '../../domain/models/logger/level';

const PREFIX_PATTERN = /^[A-Za-z0-9_-]+$/;

/** Validates runtime configuration and fills normalized values. */
export class EnvironmentValidator implements EnvValidator {
	validate(env: Env): Env {
		if (!Object.values(Format).includes(env.logger_format)) {
			throw new EnvValidationError('logger_format', 'must be plain or json');
		}
		if (!Object.values(Level).includes(env.logger_level)) {
			throw new EnvValidationError('logger_level', 'must be NONE, ERROR, WARN, INFO, or DEBUG');
		}

		if (!(['http', 'grpc'] as readonly ApiTransport[]).includes(env.api_transport)) {
			throw new EnvValidationError('api_transport', 'must be http or grpc');
		}
		if (!(['cookie', 'redis'] as readonly SessionStoreBackend[]).includes(env.session_store)) {
			throw new EnvValidationError('session_store', 'must be cookie or redis');
		}

		return {
			...env,
			api_base_url: baseUrl('api_base_url', env.api_base_url),
			session_cookie_prefix: cookiePrefix(env.session_cookie_prefix),
			redis_url: redisUrl(env.redis_url),
			redis_password:
				env.redis_password === null || env.redis_password === '' ? null : env.redis_password,
			redis_database: redisDatabase(env.redis_database),
			session_namespace: nonblank('session_namespace', env.session_namespace),
			session_ttl_ms: positiveInteger('session_ttl_ms', env.session_ttl_ms)
		};
	}
}

function baseUrl(field: string, value: string): string {
	const trimmed = value.trim();
	if (trimmed === '') {
		return '';
	}
	const reason = 'must be an absolute http(s), grpc(s), or empty URL';
	let url: URL;
	try {
		url = new URL(trimmed);
	} catch {
		throw new EnvValidationError(field, reason);
	}

	if (
		!['http:', 'https:', 'grpc:', 'grpcs:'].includes(url.protocol) ||
		url.host === '' ||
		url.username !== '' ||
		url.password !== '' ||
		url.search !== '' ||
		url.hash !== ''
	) {
		throw new EnvValidationError(field, reason);
	}

	url.pathname = url.pathname.replace(/\/+$/, '');
	return url.href.replace(/\/$/, '');
}

function redisUrl(value: string): string {
	const trimmed = value.trim();
	const reason = 'must be an absolute redis(s) URL';
	let url: URL;
	try {
		url = new URL(trimmed);
	} catch {
		throw new EnvValidationError('redis_url', reason);
	}
	if (!['redis:', 'rediss:'].includes(url.protocol) || url.host === '' || url.hash !== '') {
		throw new EnvValidationError('redis_url', reason);
	}
	return trimmed;
}

function cookiePrefix(value: string): string {
	const prefix = value.trim();
	if (!PREFIX_PATTERN.test(prefix)) {
		throw new EnvValidationError('session_cookie_prefix', 'must contain only URL-safe characters');
	}
	return prefix;
}

function nonblank(field: string, value: string): string {
	const trimmed = value.trim();
	if (trimmed === '') {
		throw new EnvValidationError(field, 'must not be blank');
	}
	return trimmed;
}

function redisDatabase(value: number): number {
	if (!Number.isInteger(value) || value < 0 || value > 0xffff_ffff) {
		throw new EnvValidationError(
			'redis_database',
			'must be a non-negative integer fitting in 32 bits'
		);
	}
	return value;
}

function positiveInteger(field: string, value: number): number {
	if (!Number.isSafeInteger(value) || value <= 0) {
		throw new EnvValidationError(field, 'must be a positive integer');
	}
	return value;
}
