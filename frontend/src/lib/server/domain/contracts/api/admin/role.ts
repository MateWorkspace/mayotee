import type { AppContext } from '../../../models/app/context';
import type { AuditResponse, PageResponse } from '../common';

export interface CreateRoleRequest {
	slug: string;
	name: string;
	description?: string;
	is_default?: boolean;
}

export interface UpdateRoleRequest {
	name?: string | null;
	description?: string | null;
	is_default?: boolean | null;
}

export interface ListRolesQuery {
	is_default?: boolean | null;
	name_contains?: string | null;
	limit?: number;
	offset?: number;
}

export interface RoleResponse {
	id: number;
	slug: string;
	name: string;
	description: string;
	is_default: boolean;
	audit: AuditResponse;
}

export interface RoleListResponse {
	data: RoleResponse[];
	page: PageResponse;
}

export interface AdminRoleApi {
	create(context: AppContext, input: CreateRoleRequest): Promise<RoleResponse>;
	update(context: AppContext, id: number, input: UpdateRoleRequest): Promise<RoleResponse>;
	delete(context: AppContext, id: number): Promise<void>;
	list(context: AppContext, query?: ListRolesQuery): Promise<RoleListResponse>;
}
