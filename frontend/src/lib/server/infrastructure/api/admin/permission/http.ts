import type {
	AdminPermissionApi,
	ListPermissionsQuery,
	PermissionGroupListResponse,
	PermissionListResponse
} from '../../../../domain/contracts/api/admin/permission';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpAdminPermissionApi implements AdminPermissionApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	list(context: AppContext, query?: ListPermissionsQuery): Promise<PermissionListResponse> {
		const TAG = 'infrastructure/api/http/admin/permission/list';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<PermissionListResponse>(context, 'v1/permissions', query)
		);
	}

	list_grouped(context: AppContext): Promise<PermissionGroupListResponse> {
		const TAG = 'infrastructure/api/http/admin/permission/list_grouped';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<PermissionGroupListResponse>(context, 'v1/permissions/grouped')
		);
	}
}
