export interface ApiClientErrorOptions {
	code: string;
	status?: number;
	cause?: unknown;
}

/** Safe API transport error shared by the HTTP and gRPC clients. */
export class ApiClientError extends Error {
	readonly code: string;
	readonly status: number | undefined;

	constructor(message: string, options: ApiClientErrorOptions) {
		super(message, options.cause === undefined ? undefined : { cause: options.cause });
		this.name = 'ApiClientError';
		this.code = options.code;
		this.status = options.status;
	}
}
