import type { PageQuery } from '../../../contracts/api/common';
import type {
	CreateApiKeyRequest,
	ListApiKeysQuery,
	SetApiKeyActiveRequest
} from '../../../contracts/api/admin/api-key';
import type {
	ApiKeyListResponse,
	ApiKeyResponse,
	IssuedApiKeyResponse
} from '../../../contracts/api/profile/api-key';

export interface AdminApiKeyUsecase {
	list(query?: ListApiKeysQuery): Promise<ApiKeyListResponse>;
	list_by_user(user_id: number, query?: PageQuery): Promise<ApiKeyListResponse>;
	create(input: CreateApiKeyRequest): Promise<IssuedApiKeyResponse>;
	rotate(id: number): Promise<IssuedApiKeyResponse>;
	set_active(id: number, input: SetApiKeyActiveRequest): Promise<ApiKeyResponse>;
	delete(id: number): Promise<void>;
}
