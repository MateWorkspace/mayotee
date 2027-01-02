import { EnvValidationError } from '../domain/contracts/validator/env';
import type { Env as EnvModel } from '../domain/models/app/env';
import { Format, parseFormat } from '../domain/models/logger/format';
import { Level, parseLevel } from '../domain/models/logger/level';
import { EnvironmentValidator } from '../infrastructure/validator/env';

const LOGGER_FORMAT = 'MAYOTEE_FE_LOGGER_FORMAT';
const LOGGER_LEVEL = 'MAYOTEE_FE_LOGGER_LEVEL';
const API_HTTP_BASE_URL = 'MAYOTEE_FE_API_HTTP_BASE_URL';
const API_GRPC_BASE_URL = 'MAYOTEE_FE_API_GRPC_BASE_URL';

const DEFAULT_LOGGER_FORMAT = Format.Plain;
const DEFAULT_LOGGER_LEVEL = Level.Info;
const DEFAULT_API_HTTP_BASE_URL = 'http://127.0.0.1:8080';
const DEFAULT_API_GRPC_BASE_URL = 'http://127.0.0.1:9090';

export type EnvSource = Readonly<Record<string, string | undefined>>;

/** Parse configuration from file or process values and validate it. */
export function buildEnv(source: EnvSource = process.env): EnvModel {
	const env: EnvModel = {
		logger_format: parseLoggerFormat(source[LOGGER_FORMAT] ?? DEFAULT_LOGGER_FORMAT),
		logger_level: parseLoggerLevel(source[LOGGER_LEVEL] ?? DEFAULT_LOGGER_LEVEL),
		api_http_base_url: source[API_HTTP_BASE_URL] ?? DEFAULT_API_HTTP_BASE_URL,
		api_grpc_base_url: source[API_GRPC_BASE_URL] ?? DEFAULT_API_GRPC_BASE_URL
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

export const Env: EnvModel = buildEnv();
