import type {
	ApiKeyListResponse,
	ApiKeyResponse,
	CreateOwnApiKeyRequest,
	IssuedApiKeyResponse,
	ProfileApiKeyApi,
	SetActiveRequest
} from '../../../../domain/contracts/api/profile/api-key';
import type { PageQuery } from '../../../../domain/contracts/api/common';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpProfileApiKeyApi implements ProfileApiKeyApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	list(context: AppContext, query?: PageQuery): Promise<ApiKeyListResponse> {
		const TAG = 'infrastructure/api/http/profile/api_key/list';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<ApiKeyListResponse>(context, 'v1/profile/api-keys', query)
		);
	}

	create(context: AppContext, input: CreateOwnApiKeyRequest): Promise<IssuedApiKeyResponse> {
		const TAG = 'infrastructure/api/http/profile/api_key/create';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<IssuedApiKeyResponse>(context, 'v1/profile/api-keys', input)
		);
	}

	set_active(context: AppContext, id: number, input: SetActiveRequest): Promise<ApiKeyResponse> {
		const TAG = 'infrastructure/api/http/profile/api_key/set_active';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.patch<ApiKeyResponse>(context, `v1/profile/api-keys/${id}`, input)
		);
	}

	delete(context: AppContext, id: number): Promise<void> {
		const TAG = 'infrastructure/api/http/profile/api_key/delete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.delete<void>(context, `v1/profile/api-keys/${id}`)
		);
	}

	rotate(context: AppContext, id: number): Promise<IssuedApiKeyResponse> {
		const TAG = 'infrastructure/api/http/profile/api_key/rotate';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<IssuedApiKeyResponse>(context, `v1/profile/api-keys/${id}/rotate`)
		);
	}
}
