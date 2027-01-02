import type {
	AdminRoleApi,
	CreateRoleRequest,
	ListRolesQuery,
	RoleListResponse,
	RoleResponse,
	UpdateRoleRequest
} from '../../../domain/contracts/api/admin/role';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { AdminRoleUsecase } from '../../../domain/usecases/api/admin/role';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class AdminRoleManagement implements AdminRoleUsecase {
	private readonly client: AdminRoleApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: AdminRoleApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	create(input: CreateRoleRequest): Promise<RoleResponse> {
		const TAG = 'application/api/admin/role/create';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to create role',
			operation: (context) => this.client.create(context, input),
			onSuccess: (context, role) =>
				logSuccess(this.logger, context, TAG, 'role created', { role_id: role.id })
		});
	}

	update(id: number, input: UpdateRoleRequest): Promise<RoleResponse> {
		const TAG = 'application/api/admin/role/update';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to update role',
			operation: (context) => this.client.update(context, id, input),
			onSuccess: (context, role) =>
				logSuccess(this.logger, context, TAG, 'role updated', { role_id: role.id })
		});
	}

	delete(id: number): Promise<void> {
		const TAG = 'application/api/admin/role/delete';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to delete role',
			operation: (context) => this.client.delete(context, id),
			onSuccess: (context) => logSuccess(this.logger, context, TAG, 'role deleted', { role_id: id })
		});
	}

	list(query?: ListRolesQuery): Promise<RoleListResponse> {
		const TAG = 'application/api/admin/role/list';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to list roles',
			operation: (context) => this.client.list(context, query)
		});
	}
}
