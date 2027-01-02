import type {
	GrantPermissionRequest,
	PermissionSlugListResponse
} from '../../../contracts/api/admin/role-permission';

export interface AdminRolePermissionUsecase {
	get(role_id: number): Promise<PermissionSlugListResponse>;
	grant(role_id: number, input: GrantPermissionRequest): Promise<void>;
	revoke(role_id: number, permission_id: number): Promise<void>;
}
