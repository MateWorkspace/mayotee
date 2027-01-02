import type {
	AdminRolePermissionApi,
	GrantPermissionRequest,
	PermissionSlugListResponse
} from '../../../../domain/contracts/api/admin/role-permission';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpAdminRolePermissionApi implements AdminRolePermissionApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	get(context: AppContext, role_id: number): Promise<PermissionSlugListResponse> {
		const TAG = 'infrastructure/api/http/admin/role_permission/get';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<PermissionSlugListResponse>(context, `v1/roles/${role_id}/permissions`)
		);
	}

	grant(context: AppContext, role_id: number, input: GrantPermissionRequest): Promise<void> {
		const TAG = 'infrastructure/api/http/admin/role_permission/grant';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<void>(context, `v1/roles/${role_id}/permissions`, input)
		);
	}

	revoke(context: AppContext, role_id: number, permission_id: number): Promise<void> {
		const TAG = 'infrastructure/api/http/admin/role_permission/revoke';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.delete<void>(context, `v1/roles/${role_id}/permissions/${permission_id}`)
		);
	}
}
