import type {
	AdminApiKeyApi,
	CreateApiKeyRequest,
	ListApiKeysQuery,
	SetApiKeyActiveRequest
} from '../../../../domain/contracts/api/admin/api-key';
import type { PageQuery } from '../../../../domain/contracts/api/common';
import type {
	ApiKeyListResponse,
	ApiKeyResponse,
	IssuedApiKeyResponse
} from '../../../../domain/contracts/api/profile/api-key';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpAdminApiKeyApi implements AdminApiKeyApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	list(context: AppContext, query?: ListApiKeysQuery): Promise<ApiKeyListResponse> {
		const TAG = 'infrastructure/api/http/admin/api_key/list';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<ApiKeyListResponse>(context, 'v1/api-keys', query)
		);
	}

	list_by_user(
		context: AppContext,
		user_id: number,
		query?: PageQuery
	): Promise<ApiKeyListResponse> {
		const TAG = 'infrastructure/api/http/admin/api_key/list_by_user';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<ApiKeyListResponse>(context, `v1/users/${user_id}/api-keys`, query)
		);
	}

	create(context: AppContext, input: CreateApiKeyRequest): Promise<IssuedApiKeyResponse> {
		const TAG = 'infrastructure/api/http/admin/api_key/create';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<IssuedApiKeyResponse>(context, 'v1/api-keys', input)
		);
	}

	rotate(context: AppContext, id: number): Promise<IssuedApiKeyResponse> {
		const TAG = 'infrastructure/api/http/admin/api_key/rotate';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<IssuedApiKeyResponse>(context, `v1/api-keys/${id}/rotate`)
		);
	}

	set_active(
		context: AppContext,
		id: number,
		input: SetApiKeyActiveRequest
	): Promise<ApiKeyResponse> {
		const TAG = 'infrastructure/api/http/admin/api_key/set_active';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.patch<ApiKeyResponse>(context, `v1/api-keys/${id}`, input)
		);
	}

	delete(context: AppContext, id: number): Promise<void> {
		const TAG = 'infrastructure/api/http/admin/api_key/delete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.delete<void>(context, `v1/api-keys/${id}`)
		);
	}
}
