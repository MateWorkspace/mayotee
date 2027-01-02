import type {
	CreateRoleRequest,
	ListRolesQuery,
	RoleListResponse,
	RoleResponse,
	UpdateRoleRequest
} from '../../../contracts/api/admin/role';

export interface AdminRoleUsecase {
	create(input: CreateRoleRequest): Promise<RoleResponse>;
	update(id: number, input: UpdateRoleRequest): Promise<RoleResponse>;
	delete(id: number): Promise<void>;
	list(query?: ListRolesQuery): Promise<RoleListResponse>;
}
