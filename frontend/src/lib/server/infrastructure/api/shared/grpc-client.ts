import { Code, ConnectError, createClient } from '@connectrpc/connect';
import type { CallOptions, Client, Transport } from '@connectrpc/connect';
import { createGrpcTransport } from '@connectrpc/connect-node';
import type { DescService } from '@bufbuild/protobuf';
import { ErrorSchema } from '@mayotee/proto/mayotee/v1/error_pb';

import type { AppContext } from '../../../domain/models/app/context';
import { ApiClientError } from '../../../domain/models/error/api';

export class GrpcClient {
	private readonly transport: Transport;

	constructor(baseUrl: string, transport?: Transport) {
		this.transport = transport ?? createGrpcTransport({ baseUrl });
	}

	client<T extends DescService>(service: T): Client<T> {
		return createClient(service, this.transport);
	}

	options(context: AppContext): CallOptions {
		const headers = new Headers();
		if (context.access_token) {
			headers.set('authorization', `Bearer ${context.access_token}`);
		}
		if (context.requestId) {
			headers.set('x-request-id', context.requestId);
		}
		return { headers };
	}

	async call<T>(operation: () => Promise<T>): Promise<T> {
		try {
			return await operation();
		} catch (error) {
			throw asGrpcApiError(error);
		}
	}
}

/** Convert a gRPC failure into the same safe error shape as HTTP. */
export function asGrpcApiError(error: unknown): ApiClientError {
	if (error instanceof ApiClientError) {
		return error;
	}
	if (error instanceof ConnectError) {
		const detail = error.findDetails(ErrorSchema)[0];
		const code = detail?.code || grpcCodeName(error.code);
		const message = detail?.message || error.rawMessage || 'The API request failed.';
		return new ApiClientError(message, {
			code,
			status: httpStatusForCode(error.code),
			cause: error
		});
	}
	if (error instanceof Error) {
		return new ApiClientError(error.message || 'The API request failed.', {
			code: 'API_GRPC_ERROR',
			cause: error
		});
	}
	return new ApiClientError('The API request failed.', {
		code: 'API_GRPC_ERROR',
		cause: error
	});
}

function grpcCodeName(code: Code): string {
	return (Code[code] ?? 'Unknown').toUpperCase();
}

function httpStatusForCode(code: Code): number {
	switch (code) {
		case Code.InvalidArgument:
			return 400;
		case Code.Unauthenticated:
			return 401;
		case Code.PermissionDenied:
			return 403;
		case Code.NotFound:
			return 404;
		case Code.AlreadyExists:
			return 409;
		case Code.ResourceExhausted:
			return 429;
		case Code.Unavailable:
			return 503;
		default:
			return 500;
	}
}
