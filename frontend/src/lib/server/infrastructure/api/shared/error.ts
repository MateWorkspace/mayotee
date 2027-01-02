import { ApiClientError } from '../../../domain/models/error/api';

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
