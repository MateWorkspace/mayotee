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
import type { HttpClient } from '../../shared/http-client';

export class HttpAdminRoleApi implements AdminRoleApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	create(context: AppContext, input: CreateRoleRequest): Promise<RoleResponse> {
		const TAG = 'infrastructure/api/http/admin/role/create';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<RoleResponse>(context, 'v1/roles', input)
		);
	}

	update(context: AppContext, id: number, input: UpdateRoleRequest): Promise<RoleResponse> {
		const TAG = 'infrastructure/api/http/admin/role/update';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.patch<RoleResponse>(context, `v1/roles/${id}`, input)
		);
	}

	delete(context: AppContext, id: number): Promise<void> {
		const TAG = 'infrastructure/api/http/admin/role/delete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.delete<void>(context, `v1/roles/${id}`)
		);
	}

	list(context: AppContext, query?: ListRolesQuery): Promise<RoleListResponse> {
		const TAG = 'infrastructure/api/http/admin/role/list';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<RoleListResponse>(context, 'v1/roles', query)
		);
	}
}
