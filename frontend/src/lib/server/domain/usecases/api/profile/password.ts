import type { ChangePasswordRequest } from '../../../contracts/api/profile/password';

export interface ProfilePasswordUsecase {
	change(input: ChangePasswordRequest): Promise<void>;
}
