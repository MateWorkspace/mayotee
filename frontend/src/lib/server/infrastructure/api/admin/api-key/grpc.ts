import type { Client } from '@connectrpc/connect';
import { AdminApiKeyService } from '@mayotee/proto/mayotee/v1/admin/api_key_pb';

import type {
	AdminApiKeyApi,
	CreateApiKeyRequest,
	ListApiKeysQuery,
	SetApiKeyActiveRequest
} from '../../../../domain/contracts/api/admin/api-key';
import type { PageQuery } from '../../../../domain/contracts/api/common';
import type {
	ApiKeyListResponse,
	ApiKeyResponse,
	IssuedApiKeyResponse
} from '../../../../domain/contracts/api/profile/api-key';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';
import {
	mapApiKey,
	mapIssuedApiKey,
	mapPageResponse,
	pageRequestFromQuery,
	requiredProto
} from '../../shared/grpc-mapper';

export class GrpcAdminApiKeyApi implements AdminApiKeyApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof AdminApiKeyService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(AdminApiKeyService);
	}

	list(context: AppContext, query?: ListApiKeysQuery): Promise<ApiKeyListResponse> {
		const TAG = 'infrastructure/api/grpc/admin/api_key/list';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.list(
					{
						nameContains: query?.name_contains ?? undefined,
						page: pageRequestFromQuery(query)
					},
					this.grpc.options(context)
				);
				return {
					data: response.data.map(mapApiKey),
					page: mapPageResponse(response.page)
				};
			})
		);
	}

	list_by_user(
		context: AppContext,
		user_id: number,
		query?: PageQuery
	): Promise<ApiKeyListResponse> {
		const TAG = 'infrastructure/api/grpc/admin/api_key/list_by_user';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.listByUser(
					{ userId: BigInt(user_id), page: pageRequestFromQuery(query) },
					this.grpc.options(context)
				);
				return {
					data: response.data.map(mapApiKey),
					page: mapPageResponse(response.page)
				};
			})
		);
	}

	create(context: AppContext, input: CreateApiKeyRequest): Promise<IssuedApiKeyResponse> {
		const TAG = 'infrastructure/api/grpc/admin/api_key/create';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.create(
					{
						userId: BigInt(input.user_id),
						name: input.name,
						description: input.description ?? ''
					},
					this.grpc.options(context)
				);
				return mapIssuedApiKey(requiredProto(response.issued, 'issued'));
			})
		);
	}

	rotate(context: AppContext, id: number): Promise<IssuedApiKeyResponse> {
		const TAG = 'infrastructure/api/grpc/admin/api_key/rotate';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.rotate({ id: BigInt(id) }, this.grpc.options(context));
				return mapIssuedApiKey(requiredProto(response.issued, 'issued'));
			})
		);
	}

	set_active(
		context: AppContext,
		id: number,
		input: SetApiKeyActiveRequest
	): Promise<ApiKeyResponse> {
		const TAG = 'infrastructure/api/grpc/admin/api_key/set_active';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.setActive(
					{ id: BigInt(id), isActive: input.is_active },
					this.grpc.options(context)
				);
				return mapApiKey(requiredProto(response.apiKey, 'api_key'));
			})
		);
	}

	delete(context: AppContext, id: number): Promise<void> {
		const TAG = 'infrastructure/api/grpc/admin/api_key/delete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.delete({ id: BigInt(id) }, this.grpc.options(context));
			})
		);
	}
}
