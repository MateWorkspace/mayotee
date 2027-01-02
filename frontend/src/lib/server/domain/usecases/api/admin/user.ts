import type {
	CreateUserRequest,
	ListUsersQuery,
	ResetPasswordRequest,
	UpdateUserRequest,
	UserListResponse,
	UserResponse,
	UserViewResponse
} from '../../../contracts/api/admin/user';

export interface AdminUserUsecase {
	create(input: CreateUserRequest): Promise<UserResponse>;
	update(id: number, input: UpdateUserRequest): Promise<UserResponse>;
	delete(id: number): Promise<void>;
	reset_password(id: number, input: ResetPasswordRequest): Promise<void>;
	list(query?: ListUsersQuery): Promise<UserListResponse>;
	get(id: number): Promise<UserViewResponse>;
}
