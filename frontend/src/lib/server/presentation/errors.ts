import { ApiClientError } from '../domain/models/error/api';

export interface ErrorMessages {
	readonly fallback: string;
	readonly unauthorized?: string;
	readonly forbidden?: string;
	readonly not_found?: string;
	readonly conflict?: string;
	readonly unreachable?: string;
	readonly invalid?: (message: string) => string;
}

const UNREACHABLE = new Set(['API_NETWORK_ERROR', 'API_GRPC_ERROR', 'API_HTTP_ERROR']);

export function api_error_message(error: unknown, messages: ErrorMessages): string {
	if (!(error instanceof ApiClientError)) return messages.fallback;
	if (UNREACHABLE.has(error.code) || error.status === 503) {
		return messages.unreachable ?? 'The server could not be reached. Try again in a moment.';
	}
	if (error.status === 401)
		return messages.unauthorized ?? 'Your session is no longer valid. Sign in again.';
	if (error.status === 403) return messages.forbidden ?? 'Your role does not permit this action.';
	if (error.status === 404) return messages.not_found ?? 'That record no longer exists.';
	if (error.status === 409) return messages.conflict ?? 'That change conflicts with existing data.';
	if (error.status === 400 || error.status === 422) {
		return messages.invalid ? messages.invalid(error.message) : error.message;
	}
	return messages.fallback;
}

export function is_unauthorized(error: unknown): boolean {
	return (
		error instanceof ApiClientError && (error.status === 401 || error.code === 'UNAUTHENTICATED')
	);
}

export function error_status(error: unknown): number {
	return error instanceof ApiClientError && error.status !== undefined ? error.status : 502;
}
