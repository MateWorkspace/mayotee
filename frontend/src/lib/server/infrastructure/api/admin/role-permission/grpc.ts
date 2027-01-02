import type { Client } from '@connectrpc/connect';
import { AdminRolePermissionService } from '@mayotee/proto/mayotee/v1/admin/role_permission_pb';

import type {
	AdminRolePermissionApi,
	GrantPermissionRequest,
	PermissionSlugListResponse
} from '../../../../domain/contracts/api/admin/role-permission';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';

export class GrpcAdminRolePermissionApi implements AdminRolePermissionApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof AdminRolePermissionService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(AdminRolePermissionService);
	}

	get(context: AppContext, role_id: number): Promise<PermissionSlugListResponse> {
		const TAG = 'infrastructure/api/grpc/admin/role_permission/get';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.get(
					{ roleId: BigInt(role_id) },
					this.grpc.options(context)
				);
				return { data: [...response.permissions] };
			})
		);
	}

	grant(context: AppContext, role_id: number, input: GrantPermissionRequest): Promise<void> {
		const TAG = 'infrastructure/api/grpc/admin/role_permission/grant';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.grant(
					{
						roleId: BigInt(role_id),
						permissionId: BigInt(input.permission_id)
					},
					this.grpc.options(context)
				);
			})
		);
	}

	revoke(context: AppContext, role_id: number, permission_id: number): Promise<void> {
		const TAG = 'infrastructure/api/grpc/admin/role_permission/revoke';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.revoke(
					{
						roleId: BigInt(role_id),
						permissionId: BigInt(permission_id)
					},
					this.grpc.options(context)
				);
			})
		);
	}
}
