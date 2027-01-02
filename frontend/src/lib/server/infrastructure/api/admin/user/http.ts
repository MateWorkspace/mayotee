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
import type { HttpClient } from '../../shared/http-client';

export class HttpAdminUserApi implements AdminUserApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	create(context: AppContext, input: CreateUserRequest): Promise<UserResponse> {
		const TAG = 'infrastructure/api/http/admin/user/create';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<UserResponse>(context, 'v1/users', input)
		);
	}

	update(context: AppContext, id: number, input: UpdateUserRequest): Promise<UserResponse> {
		const TAG = 'infrastructure/api/http/admin/user/update';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.patch<UserResponse>(context, `v1/users/${id}`, input)
		);
	}

	delete(context: AppContext, id: number): Promise<void> {
		const TAG = 'infrastructure/api/http/admin/user/delete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.delete<void>(context, `v1/users/${id}`)
		);
	}

	reset_password(context: AppContext, id: number, input: ResetPasswordRequest): Promise<void> {
		const TAG = 'infrastructure/api/http/admin/user/reset_password';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.put<void>(context, `v1/users/${id}/password`, input)
		);
	}

	list(context: AppContext, query?: ListUsersQuery): Promise<UserListResponse> {
		const TAG = 'infrastructure/api/http/admin/user/list';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<UserListResponse>(context, 'v1/users', query)
		);
	}

	get(context: AppContext, id: number): Promise<UserViewResponse> {
		const TAG = 'infrastructure/api/http/admin/user/get';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<UserViewResponse>(context, `v1/users/${id}`)
		);
	}
}
