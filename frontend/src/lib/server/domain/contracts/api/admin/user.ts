import type { AppContext } from '../../../models/app/context';
import type { AuditResponse, PageResponse } from '../common';

export interface CreateUserRequest {
	role_id: number;
	name: string;
	bio?: string;
	avatar_path?: string | null;
	is_active?: boolean;
	username: string;
	password: string;
	email?: string | null;
}

export interface UpdateUserRequest {
	role_id?: number | null;
	name?: string | null;
	bio?: string | null;
	avatar_path?: string | null;
	clear_avatar_path?: boolean;
	is_active?: boolean | null;
	/** RFC 3339 timestamp, or `null`. */
	suspended_until?: string | null;
	clear_suspended_until?: boolean;
}

export interface ResetPasswordRequest {
	new_password: string;
}

export interface ListUsersQuery {
	role_id?: number | null;
	is_active?: boolean | null;
	search?: string | null;
	limit?: number;
	offset?: number;
}

export interface UserResponse {
	id: number;
	role_id: number;
	name: string;
	bio: string;
	avatar_path: string | null;
	is_active: boolean;
	suspended_until: string | null;
	audit: AuditResponse;
}

export interface UserViewResponse extends UserResponse {
	username: string | null;
	email: string | null;
}

export interface UserListResponse {
	data: UserViewResponse[];
	page: PageResponse;
}

export interface AdminUserApi {
	create(context: AppContext, input: CreateUserRequest): Promise<UserResponse>;
	update(context: AppContext, id: number, input: UpdateUserRequest): Promise<UserResponse>;
	delete(context: AppContext, id: number): Promise<void>;
	reset_password(context: AppContext, id: number, input: ResetPasswordRequest): Promise<void>;
	list(context: AppContext, query?: ListUsersQuery): Promise<UserListResponse>;
	get(context: AppContext, id: number): Promise<UserViewResponse>;
}
