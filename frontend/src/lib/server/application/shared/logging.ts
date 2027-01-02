import type { Logger } from '../../domain/contracts/utility/logger';
import type { AppContext } from '../../domain/models/app/context';
import { ApiClientError } from '../../domain/models/error/api';
import { SessionError } from '../../domain/models/error/session';
import type { Meta } from '../../domain/models/logger/meta';

/** Safe structured metadata for a failed operation. */
export function errorMetadata(error: unknown): Meta {
	if (error instanceof ApiClientError) {
		return error.status === undefined
			? { error_code: error.code }
			: { error_code: error.code, status: error.status };
	}
	if (error instanceof SessionError) {
		return { error_code: error.code };
	}
	return { error_code: 'APPLICATION_ERROR' };
}

export function logError(
	logger: Logger,
	context: AppContext,
	tag: string,
	message: string,
	error: unknown
): void {
	logger.error(context, tag, message, errorMetadata(error));
}

export function logSuccess(
	logger: Logger,
	context: AppContext,
	tag: string,
	message: string,
	meta?: Meta
): void {
	logger.info(context, tag, message, meta);
}
