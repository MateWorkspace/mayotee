import type { AppContext } from '../../../models/app/context';
import type { PageQuery } from '../common';
import type { ApiKeyListResponse, ApiKeyResponse, IssuedApiKeyResponse } from '../profile/api_key';

export interface ListApiKeysQuery {
	limit?: number;
	offset?: number;
	name_contains?: string | null;
}

export interface CreateApiKeyRequest {
	user_id: number;
	name: string;
	description?: string;
}

export interface SetApiKeyActiveRequest {
	is_active: boolean;
}

export interface AdminApiKeyApi {
	list(context: AppContext, query?: ListApiKeysQuery): Promise<ApiKeyListResponse>;
	list_by_user(
		context: AppContext,
		user_id: number,
		query?: PageQuery
	): Promise<ApiKeyListResponse>;
	create(context: AppContext, input: CreateApiKeyRequest): Promise<IssuedApiKeyResponse>;
	rotate(context: AppContext, id: number): Promise<IssuedApiKeyResponse>;
	set_active(
		context: AppContext,
		id: number,
		input: SetApiKeyActiveRequest
	): Promise<ApiKeyResponse>;
	delete(context: AppContext, id: number): Promise<void>;
}
