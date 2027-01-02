import type { AppContext } from '../../../models/app/context';
import type { PageResponse } from '../common';

export interface ListPermissionsQuery {
	name_contains?: string | null;
	limit?: number;
	offset?: number;
}

export interface PermissionResponse {
	id: number;
	slug: string;
	name: string;
	description: string;
	created_at: string;
}

export interface PermissionListResponse {
	data: PermissionResponse[];
	page: PageResponse;
}

export interface GroupedPermissionResponse extends PermissionResponse {
	action: string;
}

export interface PermissionGroupResponse {
	resource: string;
	label: string;
	permissions: GroupedPermissionResponse[];
}

export interface PermissionGroupListResponse {
	data: PermissionGroupResponse[];
}

export interface AdminPermissionApi {
	list(context: AppContext, query?: ListPermissionsQuery): Promise<PermissionListResponse>;
	list_grouped(context: AppContext): Promise<PermissionGroupListResponse>;
}
