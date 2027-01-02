import type { AdminApiKeyApi } from './api_key';
import type { AdminPermissionApi } from './permission';
import type { AdminRoleApi } from './role';
import type { AdminRolePermissionApi } from './role_permission';
import type { AdminUserApi } from './user';

export * from './api_key';
export * from './permission';
export * from './role';
export * from './role_permission';
export * from './user';

export interface AdminApi {
	user: AdminUserApi;
	role: AdminRoleApi;
	role_permission: AdminRolePermissionApi;
	permission: AdminPermissionApi;
	api_key: AdminApiKeyApi;
}
