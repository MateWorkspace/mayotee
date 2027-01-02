import type { AppContext } from '../../../models/app/context';
import type { AuditResponse, PageQuery, PageResponse } from '../common';

export interface CreateOwnApiKeyRequest {
	name: string;
	description?: string;
}

export interface SetActiveRequest {
	is_active: boolean;
}

export interface ApiKeyResponse {
	id: number;
	user_id: number;
	user_name: string;
	name: string;
	description: string;
	redacted: string;
	is_active: boolean;
	audit: AuditResponse;
}

export interface ApiKeyListResponse {
	data: ApiKeyResponse[];
	page: PageResponse;
}

/** A newly issued key. `key` is present in this response only. */
export interface IssuedApiKeyResponse {
	key: string;
	api_key: ApiKeyResponse;
}

export interface ProfileApiKeyApi {
	list(context: AppContext, query?: PageQuery): Promise<ApiKeyListResponse>;
	create(context: AppContext, input: CreateOwnApiKeyRequest): Promise<IssuedApiKeyResponse>;
	set_active(context: AppContext, id: number, input: SetActiveRequest): Promise<ApiKeyResponse>;
	delete(context: AppContext, id: number): Promise<void>;
	rotate(context: AppContext, id: number): Promise<IssuedApiKeyResponse>;
}
