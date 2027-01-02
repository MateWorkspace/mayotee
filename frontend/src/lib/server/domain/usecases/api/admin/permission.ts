import type {
	ListPermissionsQuery,
	PermissionGroupListResponse,
	PermissionListResponse
} from '../../../contracts/api/admin/permission';

export interface AdminPermissionUsecase {
	list(query?: ListPermissionsQuery): Promise<PermissionListResponse>;
	list_grouped(): Promise<PermissionGroupListResponse>;
}
