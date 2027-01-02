import type {
	AdminUserApi,
	CreateUserRequest,
	ListUsersQuery,
	ResetPasswordRequest,
	UpdateUserRequest,
	UserListResponse,
	UserResponse,
	UserViewResponse
} from '../../../domain/contracts/api/admin/user';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { AdminUserUsecase } from '../../../domain/usecases/api/admin/user';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class AdminUserManagement implements AdminUserUsecase {
	private readonly client: AdminUserApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: AdminUserApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	create(input: CreateUserRequest): Promise<UserResponse> {
		const TAG = 'application/api/admin/user/create';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to create user',
			operation: (context) => this.client.create(context, input),
			onSuccess: (context, user) =>
				logSuccess(this.logger, context, TAG, 'user created', { user_id: user.id })
		});
	}

	update(id: number, input: UpdateUserRequest): Promise<UserResponse> {
		const TAG = 'application/api/admin/user/update';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to update user',
			operation: (context) => this.client.update(context, id, input),
			onSuccess: (context, user) =>
				logSuccess(this.logger, context, TAG, 'user updated', { user_id: user.id })
		});
	}

	delete(id: number): Promise<void> {
		const TAG = 'application/api/admin/user/delete';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to delete user',
			operation: (context) => this.client.delete(context, id),
			onSuccess: (context) => logSuccess(this.logger, context, TAG, 'user deleted', { user_id: id })
		});
	}

	reset_password(id: number, input: ResetPasswordRequest): Promise<void> {
		const TAG = 'application/api/admin/user/reset_password';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to reset user password',
			operation: (context) => this.client.reset_password(context, id, input),
			onSuccess: (context) =>
				logSuccess(this.logger, context, TAG, 'user password reset', { user_id: id })
		});
	}

	list(query?: ListUsersQuery): Promise<UserListResponse> {
		const TAG = 'application/api/admin/user/list';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to list users',
			operation: (context) => this.client.list(context, query)
		});
	}

	get(id: number): Promise<UserViewResponse> {
		const TAG = 'application/api/admin/user/get';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to read user',
			operation: (context) => this.client.get(context, id)
		});
	}
}
