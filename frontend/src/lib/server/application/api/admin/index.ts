import type { AdminApiKeyUsecase } from '../../../domain/usecases/api/admin/api-key';
import type { AdminPermissionUsecase } from '../../../domain/usecases/api/admin/permission';
import type { AdminRoleUsecase } from '../../../domain/usecases/api/admin/role';
import type { AdminRolePermissionUsecase } from '../../../domain/usecases/api/admin/role-permission';
import type { AdminUserUsecase } from '../../../domain/usecases/api/admin/user';

export { AdminApiKeyManagement } from './api-key';
export { AdminPermissionManagement } from './permission';
export { AdminRoleManagement } from './role';
export { AdminRolePermissionManagement } from './role-permission';
export { AdminUserManagement } from './user';

export interface AdminApplication {
	user: AdminUserUsecase;
	role: AdminRoleUsecase;
	role_permission: AdminRolePermissionUsecase;
	permission: AdminPermissionUsecase;
	api_key: AdminApiKeyUsecase;
}
