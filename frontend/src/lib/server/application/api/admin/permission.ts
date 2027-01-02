import type {
	AdminPermissionApi,
	ListPermissionsQuery,
	PermissionGroupListResponse,
	PermissionListResponse
} from '../../../domain/contracts/api/admin/permission';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { AdminPermissionUsecase } from '../../../domain/usecases/api/admin/permission';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { runApiOperation } from '../../shared/run-api-operation';

export class AdminPermissionManagement implements AdminPermissionUsecase {
	private readonly client: AdminPermissionApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: AdminPermissionApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	list(query?: ListPermissionsQuery): Promise<PermissionListResponse> {
		const TAG = 'application/api/admin/permission/list';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to list permissions',
			operation: (context) => this.client.list(context, query)
		});
	}

	list_grouped(): Promise<PermissionGroupListResponse> {
		const TAG = 'application/api/admin/permission/list_grouped';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to list grouped permissions',
			operation: (context) => this.client.list_grouped(context)
		});
	}
}
