import type { Client } from '@connectrpc/connect';
import { AdminPermissionService } from '@mayotee/proto/mayotee/v1/admin/permission_pb';

import type {
	AdminPermissionApi,
	ListPermissionsQuery,
	PermissionGroupListResponse,
	PermissionListResponse
} from '../../../../domain/contracts/api/admin/permission';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';
import {
	mapPageResponse,
	mapPermission,
	mapPermissionGroup,
	pageRequestFromQuery
} from '../../shared/grpc-mapper';

export class GrpcAdminPermissionApi implements AdminPermissionApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof AdminPermissionService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(AdminPermissionService);
	}

	list(context: AppContext, query?: ListPermissionsQuery): Promise<PermissionListResponse> {
		const TAG = 'infrastructure/api/grpc/admin/permission/list';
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
					data: response.data.map(mapPermission),
					page: mapPageResponse(response.page)
				};
			})
		);
	}

	list_grouped(context: AppContext): Promise<PermissionGroupListResponse> {
		const TAG = 'infrastructure/api/grpc/admin/permission/list_grouped';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.listGrouped({}, this.grpc.options(context));
				return { data: response.data.map(mapPermissionGroup) };
			})
		);
	}
}
