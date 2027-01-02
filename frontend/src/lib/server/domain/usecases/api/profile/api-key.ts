import type { PageQuery } from '../../../contracts/api/common';
import type {
	ApiKeyListResponse,
	ApiKeyResponse,
	CreateOwnApiKeyRequest,
	IssuedApiKeyResponse,
	SetActiveRequest
} from '../../../contracts/api/profile/api-key';

export interface ProfileApiKeyUsecase {
	list(query?: PageQuery): Promise<ApiKeyListResponse>;
	create(input: CreateOwnApiKeyRequest): Promise<IssuedApiKeyResponse>;
	set_active(id: number, input: SetActiveRequest): Promise<ApiKeyResponse>;
	delete(id: number): Promise<void>;
	rotate(id: number): Promise<IssuedApiKeyResponse>;
}
