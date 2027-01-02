import type { Client } from '@connectrpc/connect';
import { AdminRoleService } from '@mayotee/proto/mayotee/v1/admin/role_pb';

import type {
	AdminRoleApi,
	CreateRoleRequest,
	ListRolesQuery,
	RoleListResponse,
	RoleResponse,
	UpdateRoleRequest
} from '../../../../domain/contracts/api/admin/role';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';
import {
	mapPageResponse,
	mapRole,
	pageRequestFromQuery,
	requiredProto
} from '../../shared/grpc-mapper';

export class GrpcAdminRoleApi implements AdminRoleApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof AdminRoleService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(AdminRoleService);
	}

	create(context: AppContext, input: CreateRoleRequest): Promise<RoleResponse> {
		const TAG = 'infrastructure/api/grpc/admin/role/create';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.create(
					{
						slug: input.slug,
						name: input.name,
						description: input.description ?? '',
						isDefault: input.is_default ?? false
					},
					this.grpc.options(context)
				);
				return mapRole(requiredProto(response.role, 'role'));
			})
		);
	}

	update(context: AppContext, id: number, input: UpdateRoleRequest): Promise<RoleResponse> {
		const TAG = 'infrastructure/api/grpc/admin/role/update';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.update(
					{
						id: BigInt(id),
						name: input.name ?? undefined,
						description: input.description ?? undefined,
						isDefault: input.is_default ?? undefined
					},
					this.grpc.options(context)
				);
				return mapRole(requiredProto(response.role, 'role'));
			})
		);
	}

	delete(context: AppContext, id: number): Promise<void> {
		const TAG = 'infrastructure/api/grpc/admin/role/delete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.delete({ id: BigInt(id) }, this.grpc.options(context));
			})
		);
	}

	list(context: AppContext, query?: ListRolesQuery): Promise<RoleListResponse> {
		const TAG = 'infrastructure/api/grpc/admin/role/list';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.list(
					{
						isDefault: query?.is_default ?? undefined,
						nameContains: query?.name_contains ?? undefined,
						page: pageRequestFromQuery(query)
					},
					this.grpc.options(context)
				);
				return {
					data: response.data.map(mapRole),
					page: mapPageResponse(response.page)
				};
			})
		);
	}
}
