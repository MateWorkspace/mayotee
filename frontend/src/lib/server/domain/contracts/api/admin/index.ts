import type { AdminApiKeyApi } from './api-key';
import type { AdminPermissionApi } from './permission';
import type { AdminRoleApi } from './role';
import type { AdminRolePermissionApi } from './role-permission';
import type { AdminUserApi } from './user';

export * from './api-key';
export * from './permission';
export * from './role';
export * from './role-permission';
export * from './user';

export interface AdminApi {
	user: AdminUserApi;
	role: AdminRoleApi;
	role_permission: AdminRolePermissionApi;
	permission: AdminPermissionApi;
	api_key: AdminApiKeyApi;
}
