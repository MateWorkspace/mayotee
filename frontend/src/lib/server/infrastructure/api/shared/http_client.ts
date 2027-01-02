import type { AppContext } from '../../../domain/models/app/context';
import { ApiClientError } from '../../../domain/models/error/api';

export class HttpClient {
	private readonly baseUrl: string;

	constructor(baseUrl: string) {
		this.baseUrl = baseUrl.endsWith('/') ? baseUrl : `${baseUrl}/`;
	}

	get<T>(context: AppContext, path: string, query?: object): Promise<T> {
		return this.request<T>({ context, method: 'GET', path, query });
	}

	post<T>(context: AppContext, path: string, json?: unknown): Promise<T> {
		return this.request<T>({ context, method: 'POST', path, json });
	}

	patch<T>(context: AppContext, path: string, json?: unknown): Promise<T> {
		return this.request<T>({ context, method: 'PATCH', path, json });
	}

	put<T>(context: AppContext, path: string, json?: unknown): Promise<T> {
		return this.request<T>({ context, method: 'PUT', path, json });
	}

	putForm<T>(context: AppContext, path: string, form: FormData): Promise<T> {
		return this.request<T>({ context, method: 'PUT', path, form });
	}

	delete<T = void>(context: AppContext, path: string): Promise<T> {
		return this.request<T>({ context, method: 'DELETE', path });
	}

	private async request<T>(options: {
		context: AppContext;
		method: string;
		path: string;
		query?: object;
		json?: unknown;
		form?: FormData;
	}): Promise<T> {
		const { context, method, path, query, json, form } = options;
		let url: URL;
		try {
			url = new URL(path, this.baseUrl);
			appendQuery(url, query);
		} catch (error) {
			throw new ApiClientError('The API request URL is invalid.', {
				code: 'API_URL_INVALID',
				cause: error
			});
		}

		const headers = new Headers();
		if (context.access_token) {
			headers.set('authorization', `Bearer ${context.access_token}`);
		}
		if (context.requestId) {
			headers.set('x-request-id', context.requestId);
		}

		let body: BodyInit | undefined;
		if (json !== undefined) {
			headers.set('content-type', 'application/json');
			try {
				body = JSON.stringify(json);
			} catch (error) {
				throw new ApiClientError('The API request body could not be serialized.', {
					code: 'API_REQUEST_INVALID',
					cause: error
				});
			}
		} else if (form !== undefined) {
			body = form;
		}

		let response: Response;
		try {
			response = await fetch(url, { method, headers, body });
		} catch (error) {
			throw new ApiClientError('The API could not be reached.', {
				code: 'API_NETWORK_ERROR',
				cause: error
			});
		}

		if (!response.ok) {
			let payload: unknown;
			try {
				payload = await response.json();
			} catch {
				payload = undefined;
			}
			throw errorFromResponse(response.status, payload);
		}

		if (response.status === 204) {
			return undefined as T;
		}

		let text: string;
		try {
			text = await response.text();
		} catch (error) {
			throw new ApiClientError('The API response could not be read.', {
				code: 'API_RESPONSE_READ_FAILED',
				status: response.status,
				cause: error
			});
		}
		if (text.length === 0) {
			return undefined as T;
		}
		try {
			return JSON.parse(text) as T;
		} catch (error) {
			throw new ApiClientError('The API returned an invalid JSON response.', {
				code: 'API_RESPONSE_INVALID',
				status: response.status,
				cause: error
			});
		}
	}
}

function appendQuery(url: URL, query?: object): void {
	if (!query) {
		return;
	}
	for (const [key, value] of Object.entries(query)) {
		if (value === undefined || value === null) {
			continue;
		}
		url.searchParams.set(key, String(value));
	}
}

function errorFromResponse(status: number, payload: unknown): ApiClientError {
	if (payload !== null && typeof payload === 'object') {
		const record = payload as Record<string, unknown>;
		if (typeof record.code === 'string' && typeof record.message === 'string') {
			return new ApiClientError(record.message, { code: record.code, status });
		}
	}
	return new ApiClientError(`The API request failed with status ${status}.`, {
		code: 'API_HTTP_ERROR',
		status
	});
}
