import type { Logger } from '../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../domain/models/app/context';
import { ApiClientError } from '../../../domain/models/error/api';
import type { Meta } from '../../../domain/models/logger/meta';

/** Turn any thrown value into a safe transport error. */
export function asApiClientError(error: unknown): ApiClientError {
	if (error instanceof ApiClientError) {
		return error;
	}
	if (error instanceof Error) {
		return new ApiClientError(error.message || 'The API request failed.', {
			code: 'API_CLIENT_ERROR',
			cause: error
		});
	}
	return new ApiClientError('The API request failed.', {
		code: 'API_CLIENT_ERROR',
		cause: error
	});
}

/** Run an API call, log failures through the injected logger, and rethrow. */
export async function withApiLogging<T>(
	logger: Logger,
	context: AppContext,
	tag: string,
	operation: () => Promise<T>
): Promise<T> {
	try {
		return await operation();
	} catch (error) {
		const apiError = asApiClientError(error);
		const meta: Meta =
			apiError.status === undefined
				? { error_code: apiError.code }
				: { error_code: apiError.code, status: apiError.status };
		logger.error(context, tag, apiError.message, meta);
		throw apiError;
	}
}
