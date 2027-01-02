import { EnvValidationError } from '../domain/contracts/validator/env';
import type { ApiTransport, Env as EnvModel, SessionStoreBackend } from '../domain/models/app/env';
import { Format, parseFormat } from '../domain/models/logger/format';
import { Level, parseLevel } from '../domain/models/logger/level';
import { EnvironmentValidator } from '../infrastructure/validator/env';

const LOGGER_FORMAT = 'MAYOTEE_FE_LOGGER_FORMAT';
const LOGGER_LEVEL = 'MAYOTEE_FE_LOGGER_LEVEL';
const API_TRANSPORT = 'MAYOTEE_FE_API_TRANSPORT';
const API_BASE_URL = 'MAYOTEE_FE_API_BASE_URL';
const SESSION_STORE = 'MAYOTEE_FE_SESSION_STORE';
const SESSION_COOKIE_SECURE = 'MAYOTEE_FE_SESSION_COOKIE_SECURE';
const SESSION_COOKIE_PREFIX = 'MAYOTEE_FE_SESSION_COOKIE_PREFIX';
const REDIS_URL = 'MAYOTEE_FE_REDIS_URL';
const REDIS_PASSWORD = 'MAYOTEE_FE_REDIS_PASSWORD';
const REDIS_DATABASE = 'MAYOTEE_FE_REDIS_DATABASE';
const SESSION_NAMESPACE = 'MAYOTEE_FE_SESSION_NAMESPACE';
const SESSION_TTL_MS = 'MAYOTEE_FE_SESSION_TTL_MS';

const DEFAULT_LOGGER_FORMAT = Format.Plain;
const DEFAULT_LOGGER_LEVEL = Level.Info;
const DEFAULT_API_TRANSPORT: ApiTransport = 'http';
const DEFAULT_API_BASE_URL = 'http://127.0.0.1:8080';
const DEFAULT_SESSION_STORE: SessionStoreBackend = 'cookie';
const DEFAULT_SESSION_COOKIE_SECURE = 'false';
const DEFAULT_SESSION_COOKIE_PREFIX = 'mayotee';
const DEFAULT_REDIS_URL = 'redis://127.0.0.1:6379';
const DEFAULT_REDIS_PASSWORD = '';
const DEFAULT_REDIS_DATABASE = '0';
const DEFAULT_SESSION_NAMESPACE = 'mayotee:session';
const DEFAULT_SESSION_TTL_MS = '86400000';

export type EnvSource = Readonly<Record<string, string | undefined>>;

/** Parse configuration from file or process values and validate it. */
export function buildEnv(source: EnvSource = process.env): EnvModel {
	const redisPassword = source[REDIS_PASSWORD] ?? DEFAULT_REDIS_PASSWORD;
	const env: EnvModel = {
		logger_format: parseLoggerFormat(source[LOGGER_FORMAT] ?? DEFAULT_LOGGER_FORMAT),
		logger_level: parseLoggerLevel(source[LOGGER_LEVEL] ?? DEFAULT_LOGGER_LEVEL),
		api_transport: parseOption(
			API_TRANSPORT,
			source[API_TRANSPORT] ?? DEFAULT_API_TRANSPORT,
			['http', 'grpc'] as const,
			'must be http or grpc'
		),
		api_base_url: source[API_BASE_URL] ?? DEFAULT_API_BASE_URL,
		session_store: parseOption(
			SESSION_STORE,
			source[SESSION_STORE] ?? DEFAULT_SESSION_STORE,
			['cookie', 'redis'] as const,
			'must be cookie or redis'
		),
		session_cookie_secure: parseBoolean(
			SESSION_COOKIE_SECURE,
			source[SESSION_COOKIE_SECURE] ?? DEFAULT_SESSION_COOKIE_SECURE
		),
		session_cookie_prefix: source[SESSION_COOKIE_PREFIX] ?? DEFAULT_SESSION_COOKIE_PREFIX,
		redis_url: source[REDIS_URL] ?? DEFAULT_REDIS_URL,
		redis_password: redisPassword === '' ? null : redisPassword,
		redis_database: parseUnsignedInteger(
			REDIS_DATABASE,
			source[REDIS_DATABASE] ?? DEFAULT_REDIS_DATABASE,
			'must be a non-negative integer fitting in 32 bits'
		),
		session_namespace: source[SESSION_NAMESPACE] ?? DEFAULT_SESSION_NAMESPACE,
		session_ttl_ms: parseUnsignedInteger(
			SESSION_TTL_MS,
			source[SESSION_TTL_MS] ?? DEFAULT_SESSION_TTL_MS,
			'must be a positive integer'
		)
	};

	return new EnvironmentValidator().validate(env);
}

function parseLoggerFormat(value: string): Format {
	try {
		return parseFormat(value);
	} catch {
		throw new EnvValidationError(LOGGER_FORMAT, 'must be plain or json');
	}
}

function parseLoggerLevel(value: string): Level {
	try {
		return parseLevel(value);
	} catch {
		throw new EnvValidationError(LOGGER_LEVEL, 'must be NONE, ERROR, WARN, INFO, or DEBUG');
	}
}

function parseOption<T extends string>(
	field: string,
	value: string,
	options: readonly T[],
	reason: string
): T {
	const normalized = value.trim().toLowerCase();
	const match = options.find((option) => option === normalized);
	if (match === undefined) {
		throw new EnvValidationError(field, reason);
	}
	return match;
}

function parseBoolean(field: string, value: string): boolean {
	switch (value.trim()) {
		case 'true':
			return true;
		case 'false':
			return false;
		default:
			throw new EnvValidationError(field, 'must be true or false');
	}
}

function parseUnsignedInteger(field: string, value: string, reason: string): number {
	const trimmed = value.trim();
	if (!/^\d+$/.test(trimmed)) {
		throw new EnvValidationError(field, reason);
	}
	const parsed = Number(trimmed);
	if (!Number.isSafeInteger(parsed) || parsed > 0xffff_ffff) {
		throw new EnvValidationError(field, reason);
	}
	return parsed;
}

export const Env: EnvModel = buildEnv();
