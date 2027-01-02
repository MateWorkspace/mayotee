import type { Env } from '../../models/app/env';

/** Runtime-environment validation failure with a stable field name. */
export class EnvValidationError extends Error {
	readonly field: string;
	readonly reason: string;

	constructor(field: string, reason: string) {
		super(`${field} ${reason}`);
		this.name = 'EnvValidationError';
		this.field = field;
		this.reason = reason;
	}
}

/** Validates loaded runtime configuration and returns its normalized form. */
export interface EnvValidator {
	validate(env: Env): Env;
}
