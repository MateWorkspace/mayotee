import type { AppContext } from '../../../models/app/context';

export interface SignInRequest {
	username: string;
	password: string;
}

export interface RefreshRequest {
	refresh_token: string;
}

export interface SessionUserResponse {
	id: number;
	name: string;
	role_id: number;
	role_name: string;
	username: string | null;
	email: string | null;
}

export interface SessionResponse {
	access_token: string;
	refresh_token: string;
	user: SessionUserResponse;
	permissions: string[];
}

export interface WhoamiResponse {
	user: SessionUserResponse;
	permissions: string[];
}

export interface AuthSessionApi {
	sign_in(context: AppContext, input: SignInRequest): Promise<SessionResponse>;
	refresh(context: AppContext, input: RefreshRequest): Promise<SessionResponse>;
	whoami(context: AppContext): Promise<WhoamiResponse>;
}
