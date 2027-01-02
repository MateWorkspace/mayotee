import type { PasswordResetUsecase } from './password-reset';

export type { PasswordResetUsecase } from './password-reset';

export interface AuthUsecase {
	password_reset: PasswordResetUsecase;
}
