import type { AppContext } from '../../../models/app/context';

export interface GrantPermissionRequest {
	permission_id: number;
}

export interface PermissionSlugListResponse {
	data: string[];
}

export interface AdminRolePermissionApi {
	get(context: AppContext, role_id: number): Promise<PermissionSlugListResponse>;
	grant(context: AppContext, role_id: number, input: GrantPermissionRequest): Promise<void>;
	revoke(context: AppContext, role_id: number, permission_id: number): Promise<void>;
}
