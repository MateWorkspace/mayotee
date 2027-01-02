import type { Client } from '@connectrpc/connect';
import { AdminUserService } from '@mayotee/proto/mayotee/v1/admin/user_pb';

import type {
	AdminUserApi,
	CreateUserRequest,
	ListUsersQuery,
	ResetPasswordRequest,
	UpdateUserRequest,
	UserListResponse,
	UserResponse,
	UserViewResponse
} from '../../../../domain/contracts/api/admin/user';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';
import {
	mapPageResponse,
	mapUser,
	mapUserView,
	pageRequestFromQuery,
	requiredProto,
	timestampFromRfc3339
} from '../../shared/grpc-mapper';

export class GrpcAdminUserApi implements AdminUserApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof AdminUserService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(AdminUserService);
	}

	create(context: AppContext, input: CreateUserRequest): Promise<UserResponse> {
		const TAG = 'infrastructure/api/grpc/admin/user/create';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.create(
					{
						roleId: BigInt(input.role_id),
						name: input.name,
						bio: input.bio ?? '',
						avatarPath: input.avatar_path ?? undefined,
						isActive: input.is_active,
						username: input.username,
						password: input.password,
						email: input.email ?? undefined
					},
					this.grpc.options(context)
				);
				return mapUser(requiredProto(response.user, 'user'));
			})
		);
	}

	update(context: AppContext, id: number, input: UpdateUserRequest): Promise<UserResponse> {
		const TAG = 'infrastructure/api/grpc/admin/user/update';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.update(
					{
						id: BigInt(id),
						roleId: input.role_id == null ? undefined : BigInt(input.role_id),
						name: input.name ?? undefined,
						bio: input.bio ?? undefined,
						avatarPath: input.avatar_path ?? undefined,
						clearAvatarPath: input.clear_avatar_path ?? false,
						isActive: input.is_active ?? undefined,
						suspendedUntil:
							typeof input.suspended_until === 'string'
								? timestampFromRfc3339(input.suspended_until)
								: undefined,
						clearSuspendedUntil: input.clear_suspended_until ?? false
					},
					this.grpc.options(context)
				);
				return mapUser(requiredProto(response.user, 'user'));
			})
		);
	}

	delete(context: AppContext, id: number): Promise<void> {
		const TAG = 'infrastructure/api/grpc/admin/user/delete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.delete({ id: BigInt(id) }, this.grpc.options(context));
			})
		);
	}

	reset_password(context: AppContext, id: number, input: ResetPasswordRequest): Promise<void> {
		const TAG = 'infrastructure/api/grpc/admin/user/reset_password';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.resetPassword(
					{ id: BigInt(id), newPassword: input.new_password },
					this.grpc.options(context)
				);
			})
		);
	}

	list(context: AppContext, query?: ListUsersQuery): Promise<UserListResponse> {
		const TAG = 'infrastructure/api/grpc/admin/user/list';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.list(
					{
						roleId: query?.role_id == null ? undefined : BigInt(query.role_id),
						isActive: query?.is_active ?? undefined,
						search: query?.search ?? undefined,
						page: pageRequestFromQuery(query)
					},
					this.grpc.options(context)
				);
				return {
					data: response.data.map(mapUserView),
					page: mapPageResponse(response.page)
				};
			})
		);
	}

	get(context: AppContext, id: number): Promise<UserViewResponse> {
		const TAG = 'infrastructure/api/grpc/admin/user/get';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.get({ id: BigInt(id) }, this.grpc.options(context));
				return mapUserView(requiredProto(response.user, 'user'));
			})
		);
	}
}
