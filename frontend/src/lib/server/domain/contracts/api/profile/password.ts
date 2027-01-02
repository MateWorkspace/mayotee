import type { AppContext } from '../../../models/app/context';

export interface ChangePasswordRequest {
	current_password: string;
	new_password: string;
}

export interface ProfilePasswordApi {
	change(context: AppContext, input: ChangePasswordRequest): Promise<void>;
}
