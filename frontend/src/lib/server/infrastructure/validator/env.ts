import { EnvValidationError, type EnvValidator } from '../../domain/contracts/validator/env';
import type { Env } from '../../domain/models/app/env';
import { Format } from '../../domain/models/logger/format';
import { Level } from '../../domain/models/logger/level';

/** Validates runtime configuration and fills normalized values. */
export class EnvironmentValidator implements EnvValidator {
	validate(env: Env): Env {
		if (!Object.values(Format).includes(env.logger_format)) {
			throw new EnvValidationError('logger_format', 'must be plain or json');
		}
		if (!Object.values(Level).includes(env.logger_level)) {
			throw new EnvValidationError('logger_level', 'must be NONE, ERROR, WARN, INFO, or DEBUG');
		}

		return {
			...env,
			api_http_base_url: baseUrl('api_http_base_url', env.api_http_base_url),
			api_grpc_base_url: baseUrl('api_grpc_base_url', env.api_grpc_base_url)
		};
	}
}

function baseUrl(field: string, value: string): string {
	const reason = 'must be an absolute http(s) URL';
	let url: URL;
	try {
		url = new URL(value.trim());
	} catch {
		throw new EnvValidationError(field, reason);
	}

	if (
		!['http:', 'https:'].includes(url.protocol) ||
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
