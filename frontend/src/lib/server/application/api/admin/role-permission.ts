import type {
	AdminRolePermissionApi,
	GrantPermissionRequest,
	PermissionSlugListResponse
} from '../../../domain/contracts/api/admin/role-permission';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { AdminRolePermissionUsecase } from '../../../domain/usecases/api/admin/role-permission';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class AdminRolePermissionManagement implements AdminRolePermissionUsecase {
	private readonly client: AdminRolePermissionApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: AdminRolePermissionApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	get(role_id: number): Promise<PermissionSlugListResponse> {
		const TAG = 'application/api/admin/role_permission/get';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to read role permissions',
			operation: (context) => this.client.get(context, role_id)
		});
	}

	grant(role_id: number, input: GrantPermissionRequest): Promise<void> {
		const TAG = 'application/api/admin/role_permission/grant';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to grant permission',
			operation: (context) => this.client.grant(context, role_id, input),
			onSuccess: (context) =>
				logSuccess(this.logger, context, TAG, 'permission granted', {
					role_id,
					permission_id: input.permission_id
				})
		});
	}

	revoke(role_id: number, permission_id: number): Promise<void> {
		const TAG = 'application/api/admin/role_permission/revoke';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to revoke permission',
			operation: (context) => this.client.revoke(context, role_id, permission_id),
			onSuccess: (context) =>
				logSuccess(this.logger, context, TAG, 'permission revoked', {
					role_id,
					permission_id
				})
		});
	}
}
