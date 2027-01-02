import type { AdminApiKeyUsecase } from './api-key';
import type { AdminPermissionUsecase } from './permission';
import type { AdminRoleUsecase } from './role';
import type { AdminRolePermissionUsecase } from './role-permission';
import type { AdminUserUsecase } from './user';

export type { AdminApiKeyUsecase } from './api-key';
export type { AdminPermissionUsecase } from './permission';
export type { AdminRoleUsecase } from './role';
export type { AdminRolePermissionUsecase } from './role-permission';
export type { AdminUserUsecase } from './user';

export interface AdminUsecase {
	user: AdminUserUsecase;
	role: AdminRoleUsecase;
	role_permission: AdminRolePermissionUsecase;
	permission: AdminPermissionUsecase;
	api_key: AdminApiKeyUsecase;
}
